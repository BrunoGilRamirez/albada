# PH 4 — Analytics in Settings

## Objective

Move routine analytics under Settings. Keep saved links working, preserve the existing reports and avoid loading analytics until a user opens the report.

## Progress checkpoint — 2026-12-07

- [x] Moved the report to `/settings/analytics`, retained `/analytics` as a
  redirect that forwards query and hash, added the Settings link and removed
  Analytics from primary navigation.
- [x] Added localized navigation/report copy and moved the existing report
  tests with the page. The recorded full frontend suite (832 tests across 90
  files), typecheck, lint, format check and build passed; see the
  [daily changelog](../../changelog/2026-12-07.md).
- [ ] Verify the complete route/click path and lazy loading in the packaged
  Windows app, including legacy navigation, language switching, themes and a
  narrow window. Automated tests do not replace this acceptance.

PH4 remains open until packaged navigation acceptance is recorded. Continue at
PH 1.7 first; the project execution index still points there.

## Audit — 2026-12-16

The report tests moved but still mount /analytics. Canonical test routes, shell key cleanup, route integration and packaged navigation remain open.

## Starting point

`src/App.tsx` uses a flat list of child routes under the main layout and
a shared `lazyRoute` helper. `AppSidebar.tsx` exposes Analytics as a primary
link today. `src/app/settings/page.tsx` already lists links to Commitments,
Availability, Legacy Import and Notifications. The report calls
`getBlockRecurrenceAnalytics` through `src/lib/api/blockApi.ts`.

## Agent routing

| Subphase | Role |
| --- | --- |
| 4.1 Canonical route | L1 |
| 4.2 Settings link and primary navigation | L1 |
| 4.3 Localization and neutral report copy | L1 |
| 4.4 Route and click-path tests | L1 |
| 4.5 Data and loading regressions | L1 |
| 4.6 Focused and packaged verification | L0 |

## 4.1 — Canonical route

**Objective.** Give the existing report one canonical Settings URL.

- [x] **P0** Move `src/app/analytics/page.tsx` to
  `src/app/settings/analytics/page.tsx`.
  - Preserve the default export and update any relative imports that
    resolve differently after the move. Use existing source aliases.
  - Retain `PageContainer`, page H1, filter form, cards and loading/error states.
  - Keep all date handling and result state in the report component.
- [x] **P0** Add the route below `settings/notifications` in `src/App.tsx`.

  ```tsx
  {
    path: "settings/analytics",
    element: lazyRoute(() => import("./app/settings/analytics/page")),
  },
  ```

  - Keep it under the existing layout alongside other Settings sections.
  - Reuse `lazyRoute` and its Suspense fallback.
  - Do not import the report eagerly from Settings or AppSidebar.
- [x] **P0** Replace the old Analytics route with a redirect.
  - Use `Navigate` and `useLocation` from the existing `react-router` import.
  - Forward only `search` and `hash`. Use explicit canonical pathname.

  ```tsx
  function LegacyAnalyticsRedirect() {
    const { search, hash } = useLocation();
    return (
      <Navigate to={{ pathname: "/settings/analytics", search, hash }} replace />
    );
  }
  ```

  - Replace the previous `analytics` route element with this component.
  - Redirect keeps older bookmarks useful and avoids a back-button loop.
  - Existing filters stay in component state, so forwarding a query does
    not add a new filter URL contract.

**Done when** both the canonical URL and legacy URL open one lazy report component.

## 4.2 — Settings link and primary navigation

**Objective.** Expose Analytics next to the other Settings subsections.

- [x] **P0** In `src/components/navigation/AppSidebar.tsx` delete the
  `{ to: "/analytics", labelKey: "analytics" }` row from `NAV_ITEMS`.
  - Keep `{ to: "/settings", labelKey: "settings" }` with its current
    non-exact match so nested pages activate it.
  - Preserve ordering and destinations for all other primary items.
  - Keep the notification bell and theme switch behavior unchanged.
- [x] **P0** In `src/app/settings/page.tsx` add a Link after Notifications
  using its exact button-class pattern.

  ```tsx
  <Link
    to="/settings/analytics"
    className="joi-btn joi-btn--secondary rounded-md border px-3 py-1.5 text-sm"
  >
    {t("settings.sections.analytics")}
  </Link>
  ```

  - Keep the link in the existing navigation region with
    `t("settings.sections.aria")`. Let normal tab order follow link order.
  - Open this destination in the same window.
  - Keep visiting Settings independent of report API calls.
- [x] **P0** Add a visible back-to-Settings link beside or before the report
  heading. Use `Link to="/settings"` and a localized label.
  - Preserve the report card's Review routine action targeting `/`.
  - Avoid adding an Analytics shortcut to Today, Calendar or the shell.
- [ ] **P1** Locate the old route's production callers with
  `rg -n '/analytics|shell.nav.analytics|settings.sections' src e2e`.
  Update internal links and test fixtures to the new canonical route, leaving
  the intentional compatibility path in `App.tsx`.

**Done when** Settings is the visible entry point and the sidebar selects Settings there.

## 4.3 — Localization and neutral report copy

**Objective.** Use the existing locales and keep the report's neutral terminology.

- [ ] **P0** In `src/lib/i18n/resources.ts` add `analytics: string` to
  `settings.sections` and `backToSettings: string` to `analytics`.
  Add entries to the four files under `src/lib/i18n/locales/`.

  | Locale | `settings.sections.analytics` | `analytics.backToSettings` |
  | --- | --- | --- |
  | en-US | Analytics | Back to Settings |
  | es-ES | Analíticas | Volver a Configuración |
  | de-DE | Analysen | Zurück zu den Einstellungen |
  | fr-FR | Analyses | Retour aux paramètres |

  - Check the existing locale's Settings terminology and capitalization.
  - After searching call sites, remove the unused `shell.nav.analytics`
    key from the translation contract, catalogs and sidebar test fixture.
  - Keep `analytics.title` and the `analytics` report namespace.
- [x] **P1** Preserve `AnalyticsSeriesCard.tsx` and
  `AnalyticsTrendTable.tsx` semantics.
  - Keep unrecorded counts labeled as unrecorded and visually neutral.
  - Keep hidden rates and partial coverage display unchanged.
  - Keep historical/out-of-range routine labels and date formatting.
  - Avoid displaying summaries, badges or scores on Settings.
- [ ] **P1** Extend the existing locale/parity test coverage.
  - For EN/ES/DE/FR verify link and back-link name.
  - Change the active locale while the report is mounted and assert its
    labels refresh without rewriting the user-authored routine name.

**Done when** the route move has translated navigation and the report still reads neutrally.

## 4.4 — Route and click-path tests

**Objective.** Exercise the same route wiring and navigation users will get.

- [ ] **P0** Relocate `page.test.tsx` and `page.locale.test.tsx` to
  `src/app/settings/analytics/`. Fix imports, `initialEntries` and the
  test route path to `/settings/analytics`.
  - Preserve assertions about valid and inverted ranges and loading.
  - Preserve coverage for empty state, partial coverage, out-of-range
    labels, localized dates, and Review routine.
- [ ] **P0** In `src/components/navigation/shell.locale.test.tsx` use
  accessible link queries in each locale.
  - Sidebar contains Settings, Journal and Therapy as before.
  - Sidebar contains zero links to `/analytics` or `/settings/analytics`.
  - On `/settings/analytics` assert Settings has `aria-current="page"`.
- [ ] **P0** Extend `src/app/settings/page.test.tsx` to assert one
  Analytics link with the canonical href and no report IPC call when
  rendering Settings. Keep existing restore/backup tests independent.
- [ ] **P0** Use the actual route configuration for a route integration
  test. If necessary, extract the existing array to a named
  `appRoutes` export used by both browser and memory routers, preserving
  the current router behavior and error boundary.
  - With initial entries `["/settings", "/analytics?ref=old#report"]`,
    assert the location becomes `/settings/analytics?ref=old#report`.
  - Navigate back once and expect `/settings`.
  - With direct canonical navigation expect the same report heading.
  - Click Back to Settings from the report and assert its link target.
  - Click Review routine from a card and assert Today instead.

- [ ] **P1** Add an inspectable location marker for the memory-router test.
  Render it as a test component or inspect `router.state.location`.

  ```tsx
  const router = createMemoryRouter(appRoutes, {
    initialEntries: ["/settings", "/analytics?ref=old#report"],
    initialIndex: 1,
  });
  render(<RouterProvider router={router} />);
  await waitFor(() => {
    expect(router.state.location).toMatchObject({
      pathname: "/settings/analytics",
      search: "?ref=old",
      hash: "#report",
    });
  });
  await act(async () => { await router.navigate(-1); });
  expect(router.state.location.pathname).toBe("/settings");
  ```

  - Use existing provider/mocking patterns for settings, theme and IPC.
  - Reset the router between tests so search or hash from one case
    cannot leak to another. Import actual production route records.
  - Add a second legacy case with no query/hash to establish the canonical
    blank values, and a direct Settings link case using a user click.

**Done when** tests cover the route transition, exact legacy redirect and Settings navigation.

## 4.5 — Data and loading regressions

**Objective.** Prove settings navigation preserves the report's read-only data path.

- [x] **P0** Retain `getBlockRecurrenceAnalytics(workspace.id, from, to)`,
  its response schemas and `src-tauri/src/repos/block_recurrence_analytics_repo.rs`.
  - Keep resolving the workspace through `ensureDefaultWorkspace`.
  - Preserve `YYYY-MM-DD` strings passed by the date filters.
  - Keep the active-request guard that prevents unmounted reports from
    setting state. Use mocked delayed promises for the route transition case.
- [ ] **P0** Use this matrix in the existing report tests.

  | Scenario | Expected report behavior |
  | --- | --- |
  | First visit | Existing default range reaches read-only API |
  | Apply valid new range | Exact date strings reach one new query |
  | Apply inverted range | Localized validation, no new query |
  | Load returns empty | Existing no-routines message |
  | Load fails | Visible error state with no secret paths or payload |
  | Leave while loading | Settings stays visible after deferred response |
  | React StrictMode | Existing guards prevent stale result overwrite |
  | Partial coverage | Missing observations remain neutral |
  | Report opened from old URL | Same data request as canonical path |
  | Open Settings only | Zero calls to analytics command |

- [x] **P0** Inspect changes for modifications outside navigation and tests.
  Analytics still reads recurring block series, status and range data.
  Keep therapy, ordinary journal entries and collection metadata out of its API.
- [ ] **P1** In a production build, start at Settings and inspect dev build
  evidence or network trace to confirm the report route remains lazy.
  Opening Analytics may fetch its report chunk; opening Settings does not.

- [ ] **P1** Keep fixtures and the command boundary assertions concrete.
  - Start with a fixture range `2026-11-01` through `2026-11-07`
    and workspace ID `w1`. After Apply, assert
    `getBlockRecurrenceAnalytics("w1", "2026-11-01", "2026-11-07")`.
  - Change to `2026-11-08` through `2026-11-07` and assert
    the recorded number of successful calls does not increase.
  - Reset mock histories between tests. Let successful workspace promises
    settle before checking results so a pending call cannot fulfill later.
  - Mock a known series with unrecorded observations and a zero series
    response in separate cases. Assert the difference in heading and
    accessible text rather than raw snapshot comparisons.
  - When leaving during a request, resolve it before the last assertion
    and verify no report-only status or error shows in Settings.

**Done when** data, timing, status labels and privacy are unchanged through the new route.

## 4.6 — Focused and packaged verification

**Objective.** Verify the real navigation and close the feature checklist.

- [x] **P0** Run the focused commands.

  ```powershell
  npm run typecheck
  npm run lint
  npm run test -- analytics settings shell.locale parity
  npm run build
  ```

- [ ] **P0** Run this sequence against the built app with a synthetic local
  workspace containing one recurring block.
  1. Launch Albada and scan the primary sidebar.
  2. Open Settings and confirm Analytics is listed beside other sections.
  3. Open Analytics and confirm that Settings remains selected.
  4. Apply a one-week valid range and inspect an observed and unobserved day.
  5. Apply an inverted range and verify the inline validation.
  6. Return using the Settings link. Reopen and confirm the report renders.
  7. Switch UI language and repeat the link/back navigation.
- [ ] **P1** Verify the legacy direct path separately in the router test
  if the packaged shell has no location bar. Add the command outputs and
  manual cases to the changelog and point the index to PH 5.1.

- [ ] **P1** Run a focused route-reference sweep.

  ```powershell
  rg -n '"/analytics"|"/settings/analytics"|shell\.nav\.analytics' src e2e
  rg -n 'getBlockRecurrenceAnalytics' src/app
  git diff --name-only
  ```

  - The old route in routing code is intentional. The old route in tests
    is allowed only in compatibility cases.
  - The report API call remains in the Settings analytics page and tests.
    It should be absent from the Settings index and sidebar.
  - Confirm changed production files are the route, links, page and
    translation resources. Preserve Rust/SQLite, reports and source data.

- [ ] **P1** Exercise navigation with important scope boundaries.
  - Compare drill-down card links before and after the move using a
    workspace fixture with two routines and different visible date coverage.
  - Verify the legacy History Back behavior with both `?ref=old` and
    `#report` set, and test Back to Settings from the canonical page.
  - Confirm the notification bell, Theme toggle and Therapy links remain
    accessible while Settings is the active destination. Check NavLink
    accessible current state after returning to Today.
- [ ] **P1** Validate selected state in both themes and a narrow window.
  - Check the Settings link is reachable in the existing tab order.
  - At the smallest supported window size, confirm the Settings subsection
    row wraps and the Analytics link remains visible or reachable by scroll.
  - Check the Analytics H1, back link and date labels in screen-reader
    navigation. Maintain one report H1 and the existing field relationships.
  - Record any pre-existing layout issue separately from the route move.

**Done when** the relocated report passes navigation and regression checks.
