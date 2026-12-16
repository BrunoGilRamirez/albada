# PH 0 — Contract and Baseline

## Objective

Confirm the public 0.1.1 baseline and establish the source, fixtures and acceptance checks for 0.2.0. Feature implementation begins in PH 1. Collections remains pending owner research.

## Starting point

Start at the [version index](./README.md) and read `AGENTS.md`,
`README.md`, `docs/architecture.md`, `docs/setup.md`, `docs/branching.md`,
`docs/versioning.md` and `docs/releasing.md`.

OpenCode users can read the optional `.opencode/docs/model-routing.md` for
the current models and delegation rules. L3 owns contract decisions, L2 Rust
and persistence, L1 bounded implementation, and L0 deterministic checks.
Use one numbered subphase as a session unit and keep it below 300,000 tokens.
If work crosses sessions, record the first unchecked item and relevant evidence.

## Agent routing

| Subphase | Role |
| --- | --- |
| 0.1 Verify branch and app baseline | L0 |
| 0.2 Verify data boundary and migration fixtures | L2 |
| 0.3 Confirm Windows startup and writing entry points | L2 |
| 0.4 Confirm editor menu and Analytics entry points | L1 |
| 0.5 Confirm notification and Collections boundaries | L2 |
| 0.6 Acceptance inputs for implementation sessions | L0 |
| 0.7 Baseline verification and session handoff | L0 |

## 0.1 — Verify branch and app baseline

**Objective.** Identify the exact 0.1.1 code and working-tree state.

- [x] **P0** Record the branch, current commit and separate staged from
  unstaged changes. Preserve any maintainer edits.

  ```powershell
  git status --short --branch
  git rev-parse HEAD
  git diff --cached --name-status
  git diff --name-status
  ```

  - For implementation work follow the existing short-lived branch policy.
  - Keep personal data and existing untracked files outside Git.
- [x] **P0** Compare version sources. Check these exact paths.

  | Source | Field |
  | --- | --- |
  | `package.json` | `version` |
  | `package-lock.json` | `version` and `packages[""].version` |
  | `src-tauri/tauri.conf.json` | `version` and `identifier` |
  | `src-tauri/Cargo.toml` | package `version` |
  | `src-tauri/Cargo.lock` | `[[package]]` named `albada` |
  | `docs/release-notes/0.1.1.md` | release baseline |

  - The intended baseline from the manifests is `0.1.1` and the bundle
    identifier is `io.github.brunogilramirez.albada`.
  - Record any older version shown in narrative docs as a documentation
    mismatch. Leave actual version increments to PH 7.
  - Preserve the NSIS and MSI packaging targets for the feature smoke tests.
- [x] **P1** Record the Node/npm and Rust/Cargo toolchain available in the
  execution environment. Note which packaged checks require Windows.

**Done when** the next session can identify the exact integration baseline and test environment.

## 0.2 — Verify data boundary and migration fixtures

**Objective.** Establish what data can be touched and how to prove forward upgrades.

- [x] **P0** Confirm the data path in `docs/architecture.md` is React,
  typed Tauri commands, Rust domain/repositories, SQLite.
  - Keep preference validation, authorization and transactions below IPC.
  - Use Zod wrapper validation for new DTOs crossing into React.
  - Keep SQL and filesystem paths out of components.
- [x] **P0** Inventory the public migration lineage.

  ```powershell
  Get-ChildItem -File -LiteralPath src-tauri/migrations |
    Sort-Object Name |
    Select-Object -ExpandProperty Name
  rg -n 'MIGRATIONS|_migrations|transaction' src-tauri/build.rs src-tauri/src/db/migrations.rs
  ```

  - Confirm the runtime embeds only root numbered migrations.
  - Preserve canonical `001_initial_schema.sql` and archived migrations.
  - Reserve the next available public number immediately before merging
    PH 5's migration. Keep exact filenames in that phase's context.
  - Document each persisted model change before writing its migration.
- [x] **P0** List what requires persisted change in the roadmap evidence.

  | Feature | Storage in scope |
  | --- | --- |
  | Windows startup | Current Windows user registration and initialized marker |
  | Writing language | Optional workspace settings JSON plus mounted draft override |
  | Context menu | Mounted menu state and explicit plain-text clipboard access |
  | Analytics | Existing recurring-block read-only query |
  | Notifications | Forward-only delivery metadata migration |
  | Collections | Owner-approved design pending |

- [x] **P1** Allocate fixture names for subsequent phases using fabricated
  content. Test fresh schema plus an existing 001 DB shape, attachment-free
  journal/therapy records, notification history and settings JSON.
  - Keep current foreign-key and rollback tests as the starting point.
  - Use in-memory Rust DBs or disposable temp copies. Existing app data,
    backups and legacy directories stay outside the fixture workflow.

**Done when** storage ownership and the synthetic upgrade baseline are explicit.

## 0.3 — Confirm Windows startup and writing entry points

**Objective.** Anchor PH 1 and PH 2 to the current native and UI surfaces.

- [x] **P0** Map existing startup-related source.

  ```powershell
  rg -n 'plugin\(|\.setup\(|generate_handler' src-tauri/src/lib.rs
  rg -n 'identifier|"targets"|installMode' src-tauri/tauri.conf.json
  rg -n 'LanguageSelector|ensureDefaultWorkspace' src/app/settings/page.tsx
  ```

  - Verify there is no current Windows autostart plugin or startup preference.
  - Locate current Rust command registration and main-window capabilities.
  - Confirm PH 1 can wire OS state independently of workspace loading.
  - Use PH 1's supported package cases to establish fresh and upgrade proof.
- [x] **P0** Locate the writing baseline.

  ```powershell
  rg -n 'spellCheck|lang="en-US"|addWordToNativeDictionary' src
  rg -n 'CoInitializeEx|SpellCheckerFactory|add_word_to_native_dictionary' src-tauri/src
  rg -n 'WorkspaceSettings|settings_json' src-tauri/src/domain/settings.rs
  ```

  - Record in the daily changelog that the fixed textarea tag and the
    existing Windows Add Word command are separate entry points.
  - Confirm the existing workspace UI locale path stays available.
  - Pass PH 2 findings on input scope, native word validation and current
    logging of IPC payloads. PH 2 includes the concrete logging change.
- [x] **P1** Prepare the installed baseline cases to compare.
  - File fixture with EN, ES, DE and FR tokens using no real authored data.
  - Two visible editor fields with independent selection and content.
  - One Windows profile with dictionaries and one without optional packs.
  - Keep the tests as input cases in phase docs or fabricated fixtures.

**Done when** the agent can start PH 1.1 and PH 2.1 from real code anchors.

## 0.4 — Confirm editor menu and Analytics entry points

**Objective.** Identify the existing behavior each frontend change must preserve.

- [x] **P0** Locate current format helpers in `MarkdownEditor.tsx`.
  - Note `commitNext` as the existing focus/selection commit.
  - Confirm toolbar and Ctrl+B/I/K behavior from `onKeyDown` and tests.
  - Locate the editor/preview split and localized chrome in
    `src/components/markdown/MarkdownField.tsx`.
  - Search editable consumers with `rg -l 'Markdown(Editor|Field)' src`.
  - Record which paths share the textarea and whether any screen uses the
    editor directly. PH 3 uses the existing shared action contract.
- [x] **P0** Locate Analytics route and navigation.

  ```powershell
  rg -n 'path: "analytics"|path: "settings' src/App.tsx
  rg -n '/analytics|/settings' src/components/navigation/AppSidebar.tsx
  rg -n 'getBlockRecurrenceAnalytics|ensureDefaultWorkspace' src/app/analytics
  ```

  - Capture the old `/analytics` route and integration through the shell.
  - Record that report calls are read-only and should remain lazy.
  - Keep the existing date-range, quiet labels and coverage tests.
  - Verify Settings subsections use existing link/class pattern in
    `src/app/settings/page.tsx` for the later move.
- [x] **P1** Baseline the existing keyboard commands and old Analytics saved
  link with focused tests. Carry failures forward in the handoff if present.

**Done when** PH 3 and PH 4 have known behavior to preserve and test.

## 0.5 — Confirm notification and Collections boundaries

**Objective.** Separate delivery lifecycle, history and pending domain design.

- [x] **P0** Follow the notification lifecycle:
  1. `src/main.tsx` starts `src/lib/notifications/deliveryLoop.ts`.
  2. `get_due_notifications` evaluates rule, backup and block notifications.
  3. `notification_repo.rs` expires and selects rows based on UTC days.
  4. The frontend checks permission, sends with Tauri and records an outcome.
  5. `NotificationBell.tsx` loads scheduled rows and opens history.
  6. `NotificationHistory.tsx` provides actions and target navigation.
- [x] **P0** Find these regression anchors for PH 5.

  ```powershell
  rg -n 'expire_stale_deliveries|list_due_deliveries|record_delivery_result' src-tauri/src
  rg -n 'notification_delivery_dedupe|notification_deliveries_due' src-tauri/migrations/001_initial_schema.sql
  rg -n 'isPermissionGranted|sendNotification|PENDING_STATUS' src
  ```

  - Record the current same-day gap and `now`-stamped rule generation.
  - Note the 60-second poll and existing seven-day terminal retention.
  - Keep deep-link targets, permission UX and lock-screen-safe messages
    in the test checklist.
- [x] **P0** Preserve Therapy's current privacy boundaries through PH 1–5.
  - Keep existing `therapy_collections`, `therapy_records` and
    `therapy_task_references` available for synthetic upgrade coverage.
  - Keep therapy excluded from generic views, notifications and exports.
  - Use approved source paths and synthetic data for tests.
  - Route any Collections model decision to PH 6. No guessed purpose or
    entry types appear as implementation requirements.

**Done when** notification changes are independently executable and Collections stays pending.

## 0.6 — Acceptance inputs for implementation sessions

**Objective.** Supply synthetic inputs and expected observations for the Rust,
Vitest and packaged Windows cases.

- [x] **P0** Prepare a startup decision-state fixture for PH 1.
  - Model the OS entry and initialized marker as independent booleans.
  - Case A starts missing both. First launch writes one entry and one marker.
  - Case B starts with marker present and entry absent. Relaunch remains Off.
  - Case C starts missing the marker with an entry present. Relaunch adopts it.
  - Case D fails the OS read. Expect an I/O error and zero writes.
  - Use current-user fixture identity `Albada` and an executable under
    a directory name with spaces. Use placeholders in the changelog.
- [x] **P0** Prepare a Markdown fixture for PH 2 and PH 3.

  ```markdown
  ## Synthetic entry

  Hello, mundo, Straße, bonjour and errror.

  [label](https://example.invalid/missspelld)

  A code example follows.
  ~~~js
  const wrd = "not prose";
  ~~~

  😀 A final paragraph.
  ```

  - Use synthetic fake dictionaries returning explicit accept/reject results.
  - The expected plain-text misspelling is `errror` when all selected
    dictionaries reject it. The URL target and code identifiers are excluded.
  - Reuse a two-line source `alpha\nbeta` for the formatting tests.
  - Check both an existing selection and a collapsed insertion point.
- [x] **P0** Prepare navigation and notification acceptance inputs.
  - Legacy URL `/analytics?ref=old#report` resolves to
    `/settings/analytics?ref=old#report` and replaces the legacy history entry.
  - Report date filters use a valid seven-day range and an inverted range.
  - Seed notifications at 09:00, 12:00 and 12:10 UTC. Poll at noon.
    At noon the expected desktop payload is the 12:00 record only, and
    the 09:00 record appears in history. Source records retain their dates.
  - Add a second workspace and another unreviewed missed row to exercise
    badge isolation. Review the first workspace and keep the second count.
- [x] **P1** Record scenarios by their owning phase and observable outcome.
  - Cite the supporting code or existing test path, where present.
  - Use fabricated values and stable local dates in tests, with fixed UTC
    clocks for delivery thresholds. Distinguish inputs from measured results.
  - A fixture specification is preparation. Mark its verification only
    after running the corresponding implementation check.

**Done when** the release scenarios have reproducible synthetic inputs and expected outcomes.

## 0.7 — Baseline verification and session handoff

**Objective.** Leave evidence that supports the next unchecked step.

- [x] **P0** Verify the phase order and active execution link.
  1. PH 1 — Windows startup.
  2. PH 2 — Entry language and spellcheck.
  3. PH 3 — Markdown editor context menu.
  4. PH 4 — Analytics in Settings.
  5. PH 5 — Calm notification delivery.
  6. PH 6 — Collections, pending the owner.
  7. PH 7 — Verification and release.
- [x] **P0** Run the targeted baseline checks where the toolchain is available.

  ```powershell
  npm run typecheck
  npm run test -- MarkdownEditor MarkdownField analytics settings Notification deliveryLoop
  cargo test --manifest-path src-tauri/Cargo.toml --locked migrations
  git diff --check
  ```

  - Record exact successes, failures and unavailable prerequisites.
  - Keep baseline failures separate from changes introduced by later phases.
  - Leave installed scenarios to the corresponding feature phase and PH 7.
- [x] **P0** At the end of each workday use `docs/changelog/YYYY-MM-DD.md`.
  Write phase ID, relevant source/contracts, decisions and reasons,
  verification and the next checkbox. Include the PR link and accepted,
  rejected or deferred decisions when reviewing or merging a PR.
  - Keep historical reasoning in the changelog and ordered steps in the plan.
  - Update `docs/todo/main.md` and the version index only when their
    completion conditions have evidence.
- [x] **P0** When baseline checks are recorded, mark PH 0 and hand off
  `1.1 — Registration adapter` with its required Windows environment.

Use this compact changelog shape for an actual session.

```markdown
## PH N.M — Subphase name

- Source baseline: commit and relevant module paths.
- Decisions: material change, reasoning and PR reference if applicable.
- Checks: exact command or packaged scenario and its observed result.
- Resume: first unchecked item and any prerequisite.
```

**Done when** another agent can start PH 1.1 using the index, phase and changelog.
