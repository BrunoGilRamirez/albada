# PH 5 — Calm Notification Delivery

## Objective

Send timely desktop notifications and keep missed notices available for review in Albada. Preserve source event times and prevent a restart, permission change or failed acknowledgment from replaying the backlog.

## Audit — 2026-12-16

Migration 002 and the missed status in the frontend type and history styling are present. Resume delivery logic at PH 5.2. The badge, review and paging contract remains open.

## Starting point

The poll in `src-tauri/src/commands/notifications.rs` first evaluates rules,
backup reminders and blocks, then expires old deliveries and calls
`list_due_deliveries`. Its UTC-midnight cutoff still admits stale same-day
rows. `evaluate_notification_rules_with_locale` can also stamp a missed
preferred time with `now`. Fix both paths. `NotificationBell.tsx` currently
counts up to 500 scheduled rows, including future ones.

## Agent routing

| Subphase | Role |
| --- | --- |
| 5.1 Persistence model and migration | L2 |
| 5.2 Source slots and expiry policy | L2 |
| 5.3 Blocks, backup and deadline summaries | L2 |
| 5.4 Repository claim and acknowledgment | L2 |
| 5.5 Frontend poll and permission flow | L1 |
| 5.6 History paging, badge and review | L2 |
| 5.7 Verification and handoff | L0 |

## 5.1 — Persistence model and migration

**Objective.** Add review and desktop claim state without changing existing history.

- [x] **P0** Document the state transition in the notification model docs.
  `scheduled` can become `delivered`, `failed`, `dismissed`, `snoozed` or
  `missed`. Reviewing a missed row sets `reviewed_at` on that same row.
  Keep `delivered_at` for actual acknowledged desktop sends.
- [x] **P0** Add the next root migration, initially
  `002_notification_relevance_and_review.sql` if 002 is free when merged.

  ```sql
  ALTER TABLE notification_deliveries ADD COLUMN reviewed_at TEXT;
  ALTER TABLE notification_deliveries ADD COLUMN desktop_claimed_at TEXT;
  ALTER TABLE notification_deliveries ADD COLUMN relevance_until TEXT;
  ALTER TABLE notification_deliveries ADD COLUMN event_kind TEXT;

  CREATE INDEX idx_notification_deliveries_missed_unreviewed
  ON notification_deliveries (workspace_id, scheduled_at, id)
  WHERE status = 'missed' AND reviewed_at IS NULL;
  ```

  - The existing table has no CHECK on `status`. Leave `delivery_kind`
    and its foreign key intact. Preserve all legacy rows and IDs.
  - Use `event_kind` for `block_start`, `block_boundary`, `block_overrun`,
    `preferred_slot`, `rule_window`, `snooze`, `backup_slot` and
    `deadline_summary` as appropriate. Parse known values in Rust.
  - Use RFC3339 UTC seconds as used by `insert_delivery`.
    `relevance_until` is exclusive. Legacy null uses the fixed
    `scheduled_at + 120s` rule. Never trust the safe message as a discriminator.
- [x] **P0** In `domain/notifications.rs` add `Missed` to the enum, parser and
  serializer. Extend repository row projections, inserts and DTO conversions.
  Expose `reviewed_at` in history. Keep claim timestamps native.
- [x] **P0** Add migration tests for fresh DB, 001 fixture, re-open and
  preserved terminal/future rows. Update migration tests expecting exactly 001
  to assert the correct contiguous sequence.

**Done when** old and fresh databases support missed history with intact relationships.

## 5.2 — Source slots and expiry policy

**Objective.** Compute relevance from real event times before creating a row.

- [ ] **P0** Introduce `desktop_expires_at` in `domain/notifications.rs`.
  Use `chrono::DateTime<Utc>` and a test-supplied `now`.

  ```rust
  const DESKTOP_GRACE_SECONDS: i64 = 120;

  fn within_desktop_window(
      scheduled_at: DateTime<Utc>,
      expires_at: DateTime<Utc>,
      now: DateTime<Utc>,
  ) -> bool {
      scheduled_at <= now && now < expires_at
  }
  ```

- [ ] **P0** In `evaluate_notification_rules_with_locale` keep the existing
  UTC timezone semantics, configured daily limit and enabled rule check.
  - Preferred time: resolve the due UTC date and configured time, then
    persist that slot instead of `now`. After the grace period write
    `missed` directly when the slot should have fired.
  - Window without preferred time: use the UTC start and end boundaries
    from the applicable date, including a next-day end for overnight windows.
    Preserve original start and use the configured end as expiry.
  - Quiet interval: honor the existing quiet-hours predicate at the
    actual event and at send time. A suppressed rule stays suppressed.
  - For a passed slot, create at most one history row across duplicate
    polls using a durable key containing workspace/rule and original slot.
    Skip backfilling earlier UTC days. Historical stored rows still expire.
- [ ] **P0** Keep snooze creation in `snooze_delivery` transactional.
  The successor gets its own ID, scheduled instant and 120-second expiry.
  Clear inherited claim/review values. Respect rule enabled state and
  quiet hours at delivery.
- [ ] **P1** Cover before start, at start, 119 and 120 seconds afterward,
  before and after UTC midnight, an overnight window and quiet-hours boundary.
  Validate invalid configured ranges using the current rule validation path.

- [ ] **P0** Use the same fixed-clock fixtures in the domain and repository
  tests. The example clock date is synthetic.

  | Scheduled UTC | Poll UTC | Expected |
  | --- | --- | --- |
  | `2026-11-03T09:00:00Z` | `2026-11-03T08:59:59Z` | Still scheduled |
  | `2026-11-03T09:00:00Z` | `2026-11-03T09:00:00Z` | Eligible |
  | `2026-11-03T09:00:00Z` | `2026-11-03T09:01:59Z` | Eligible |
  | `2026-11-03T09:00:00Z` | `2026-11-03T09:02:00Z` | Missed |
  | `2026-11-03T09:00:00Z` | `2026-11-03T12:00:00Z` | Missed at original slot |
  | `2026-11-03T23:59:30Z` | `2026-11-04T00:00:15Z` | Eligible if permitted by rule |
  | `2026-11-02T09:00:00Z` | `2026-11-03T12:00:00Z` | Missed, still in history |
  | `2026-11-03T12:10:00Z` | `2026-11-03T12:00:00Z` | Future, no toast and no badge |

  - Test an ordinary rule valid between 09:00 and 11:00 with no preferred
    time. At 10:45 it is still eligible. At 11:00 it expires.
  - Test an overnight 23:00–02:00 window at 01:00. Its occurrence belongs
    to the prior day; the durable key uses that original occurrence.

**Done when** a 09:00 notice detected at noon is still recorded as 09:00 and stays in history.

## 5.3 — Blocks, backup and deadline summaries

**Objective.** Keep source-specific rules and deduplication intact.

- [ ] **P0** In `domain/block_notifications.rs` pass the exact event kind
  and scheduled instant to `insert_block_event_delivery`.
  - Start uses the resolved planned instant. Require a still-planned
    occurrence in the current lifecycle and workspace.
  - Boundary uses actual start plus the estimate; require an active block.
  - Overrun uses the existing grid and current active occurrence. Keep
    future slots and avoid reconstructing a chain of old overrun ticks.
  - Recheck current block state at claim time. A completed, skipped,
    cancelled or expired block is ineligible for new desktop sends.
  - For legacy block rows without event kind, require a live planned
    or active target and the legacy 120-second window.
- [ ] **P0** In the backup reminder evaluator use the anchored backup slot,
  120-second expiry and existing dedupe key. Preserve quiet-hour deferral
  and cadence. A previously missed cycle stays missed and anchored.
- [ ] **P0** In the deadline branch reuse the existing derived aggregate and
  locale message builder. Send only a current approaching summary.
  - If only overdue tasks remain, record one missed summary per rule/UTC day.
  - Do not attach a specific task title or change task status or dates.
  - Persist the summary slot and fixed short expiry. Recheck aggregated
    approaching count before claim, including a late snooze.
- [ ] **P1** Test DST boundaries via existing block resolving helpers,
  legacy unknown event kinds, completed block before send, deferred backup,
  and overdue-only versus current approaching deadline.

**Done when** event timing stays native and no desktop notice revives outdated source work.

## 5.4 — Repository claim and acknowledgment

**Objective.** Prevent duplicate sends across overlapping polls or a restart.

- [ ] **P0** Replace midnight expiry in `repos/notification_repo.rs`.
  - Expire scheduled rows using the persisted/legacy cutoff and current
    source condition. Retain original timestamps, target and safe message.
  - Mark expired unacknowledged claims missed without replay.
  - Include missed history in existing retention and clear-history code.
    Preserve durable dedupe keys and current backup anchor semantics.
- [ ] **P0** Add `claim_desktop_notification(id)` in
  `commands/notifications.rs`. Use a transaction and a fresh clock.
  Validate enabled rule, channel, source condition and expiry from the loaded
  candidate. Then use a conditional update.

  ```sql
  UPDATE notification_deliveries
  SET desktop_claimed_at = ?1
  WHERE id = ?2
    AND status = 'scheduled'
    AND desktop_claimed_at IS NULL
    AND channel IN ('desktop', 'both');
  ```

  - Return `Some(DueNotification)` only if affected rows equals one.
  - Return `None` for expired, already claimed, superseded or missing row.
  - Return safe `AppError` on technical errors.
  - Preserve `targetEntityType` and `targetEntityId` for navigation.
- [ ] **P0** Replace `record_delivery_result` midnight guards with
  `status = 'scheduled' AND desktop_claimed_at IS NOT NULL` for the row.
  - Acknowledge accepted toast as delivered with time and clear error.
  - A failed send becomes failed with fixed safe text.
  - Treat duplicate/late acknowledgments as a no-op on terminal rows.
  - Update dismiss and snooze guards to reject already claimed rows.
- [ ] **P0** Remove `show_notification` and its invoke registration after
  checking every caller. The current tree only references the command and
  its registration. Remove the obsolete safe-message query if unused.
- [ ] **P1** Add fixed-clock tests for double claim, future dates, expired
  claim, terminal row unchanged and fresh poll after reopen.

**Done when** only one caller obtains a durable claim for an eligible notification.

## 5.5 — Frontend poll and permission flow

**Objective.** Claim after consent and immediately before handing off to Windows.

- [ ] **P0** Keep `get_due_notifications` as the evaluation/cleanup step.
  Return only eligible unclaimed desktop candidates, sorted by
  `scheduled_at` then `id`, capped at three per poll.
  Bound candidate SQL or iterate an ordered eligible query to reach the cap.
- [ ] **P0** Add `claimDesktopNotification` to `src/lib/api/notificationApi.ts`.
  Validate nullable response with the same model as DueNotification.
  - In `deliveryLoop.ts` get candidates, check OS permission and then claim
    immediately before each send. Skip null claims. Use claimed content and
    target for the same existing `sendNotification` payload.
  - Keep `pollInProgress` and the existing boot and 60-second timer.
  - Drop the process-only attempted-ID set once durable claims cover it.
  - Never mark success before the plugin send completes.
  - Continue after a failed send; don't release a claim for retry.
- [ ] **P1** Test permission denied, permission then granted after expiry,
  empty candidate set, double trigger, claim null, send failure, result
  failure and a cap of three. Preserve consent UI and deep-link payload.
  After a poll settles emit one local history-change signal for the bell.

**Done when** permission and restart behavior cannot replay an expired notice.

## 5.6 — History paging, badge and review

**Objective.** Count unreviewed missed notices without coupling review to delivery.

- [ ] **P0** In `commands/notification_deliveries.rs` add
  `get_notification_review_count(workspace_id)`.
  Count missed rows whose `reviewed_at IS NULL` plus due actionable scheduled
  notices with no claim. Exclude future notices and terminal non-missed rows.
  Return a number from SQL; avoid downloading a history page for the count.
- [ ] **P0** Add `mark_missed_notifications_reviewed(workspace_id, ids)`.
  - Limit to a displayed page of IDs, deduplicate and bind each parameter.
  - Use one transaction with `workspace_id`, `status = 'missed'` and
    `reviewed_at IS NULL`. Return number changed. Empty list returns zero.
  - Extend the list DTO with an optional cursor on `(scheduled_at, id)`
    ordered descending. Keep existing filters and command limits. Use the
    last displayed row for Load more and deduplicate by ID in React.
- [ ] **P0** Add `missed` to `src/lib/types.ts`, notification schemas,
  `NotificationHistory.tsx` status mapping and all four catalogs.
  - Show original scheduled time. Provide Mark as reviewed for displayed
    missed rows. Keep reviewed rows visible. Retain row navigation when
    the target is still valid.
  - Keep Snooze and Dismiss only for unclaimed scheduled rows.
  - Keep the existing Clear history control. Preserve seven-day retention
    and terminal-only clearing; test the exact boundary.
- [ ] **P1** In `NotificationBell.tsx` read the new typed count on load,
  panel open, history mutation and the poll signal. Guard revisions and
  remove listeners on unmount. Preserve `99+` for large counts and
  localized accessible text. Verify 20 missed notices can be reviewed.

- [ ] **P0** Implement review and newest-first paging with bound parameters.

  ```sql
  UPDATE notification_deliveries
  SET reviewed_at = ?1
  WHERE workspace_id = ?2
    AND status = 'missed'
    AND reviewed_at IS NULL
    AND id IN (/* one bound parameter per validated ID */);
  ```

  ```sql
  SELECT id, scheduled_at, status, reviewed_at
  FROM notification_deliveries
  WHERE workspace_id = ?1
    AND (?2 IS NULL OR scheduled_at < ?2
         OR (scheduled_at = ?2 AND id < ?3))
  ORDER BY scheduled_at DESC, id DESC
  LIMIT ?4;
  ```

  - Extend the real history projection in the repository, including the
    existing safe message and target fields.
  - Validate that cursor timestamp and ID are present together.
  - Compute missed count with `COUNT(*)` over workspace and
    `status = 'missed' AND reviewed_at IS NULL`. Reuse the due-query
    eligibility rules for the scheduled count before summing.
  - Pages sharing the same timestamp sort by ID consistently.
  - Test a terminal row from another workspace and one newly inserted
    missed row after requesting the first page. Review must leave both unchanged
    unless explicitly visible and selected in the appropriate workspace.

**Done when** history stays reviewable and badge changes follow actual due or missed rows.

## 5.7 — Verification and handoff

**Objective.** Prove the closed-app and resume paths on packaged Windows.

- [ ] **P0** Run `cargo test --manifest-path src-tauri/Cargo.toml notification`,
  `npm run test -- Notification deliveryLoop parity`, typecheck, Rust format,
  Clippy and the Windows bundle build.
- [ ] **P0** Use a synthetic workspace with old, now and future events.
  1. Seed a 09:00 scheduled row and a 12:00 slot, then open at 12:00.
  2. Confirm only the 12:00 toast. Verify 09:00 appears as Missed.
  3. Run the first poll again and reopen Albada. Confirm no repeat.
  4. Schedule a future reminder, sleep/resume past it and verify history.
  5. Confirm quiet hours, permission changes, review and target navigation.
  6. Include twenty missed rows and check the count and Mark as reviewed.
  7. Confirm toast and history exclude all private journal/therapy text.
- [ ] **P1** Record repeatable results and any packaged limitation. Hand
  off to PH 6 with its owner-input gate still visible.

**Done when** desktop and history behavior pass with an actual Windows install.
