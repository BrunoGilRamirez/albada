# PH 4 — Tablets and resizable windows

## Objective

Use additional tablet space to make the same workflows easier to scan and navigate. Treat rotation and split-screen as runtime size changes.

## Starting point

PH 2 owns the shell and width classes. PH 3 owns user workflows and the editor. The tablet references are the compact Galaxy Tab A11 and the Redmi Pad 2 11-inch. Android 16 applies adaptive behavior to many apps on displays at least 600 dp wide in smallest dimension. [Android orientation and resizability](https://developer.android.com/develop/adaptive-apps/guides/app-orientation-aspect-ratio-resizability)

## 4.1 — Work at medium and expanded sizes

- [ ] **P0** Update `src/components/navigation/PageContainer.tsx` and shared design-system styles to preserve a readable editor measure and bounded forms while allowing lists and planning surfaces to use available width. At medium widths, prefer a single content pane beside compact navigation where both fit. At expanded widths, arrange Today primary work and secondary sections side by side when the sections have sufficient width. Reuse the same component instances and source order. Journal content retains a bounded reading width in both orientations.
- [ ] **P0** In `src/app/today/page.tsx`, `src/app/tasks/page.tsx`, `src/components/tasks/StandaloneTaskList.tsx` and `src/app/journal/page.tsx`, test wide grids and narrow fallback. Preserve sorting, filtering, active routes and links. Check fixed-width action groups, long Markdown code lines and empty lists. Horizontal scrolling is allowed inside a deliberate table or code region if keyboard and touch can reach it.
- [ ] **P0** Verify draft and selection continuity when resizing the already-mounted editor or planning dialog. Do not key business state off width/height. At 599/600 and 839/840 and when entering split-screen, keep the same record, unsaved buffer and selected plan tasks. Test both orientations, Android system font scaling, and native external keyboard if available.
- [ ] **P1** Inspect toolbar focus with a mouse/keyboard on tablet, and IME with soft navigation. The layout switches by space on desktop or Android alike, while platform-specific settings remain controlled by availability. Do not force fixed orientation to mask overflow.

**Done when** 8.7-inch and 11-inch profiles complete the same offline journey in portrait and landscape, and a draft survives switching to a narrow split-screen window. Desktop remains usable at the existing Windows window sizes.
