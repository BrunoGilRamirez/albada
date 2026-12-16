# PH 2 — Responsive shell and navigation

## Objective

Give phones reachable navigation and scrollable content while retaining the shared routes and desktop sidebar.

## Starting point

`src/App.tsx` owns the routes. `src/app/layout.tsx` renders `AppSidebar` and `Outlet`. `NAV_ITEMS` in `src/components/navigation/AppSidebar.tsx` supplies localized links. The prototype changes only Sidebar classes and `src/styles/design-system.css`. Replace the prototype's temporary eight-item grid if necessary. Reuse existing design-system color, rhythm and focus tokens.

## 2.1 — Implement compact and wide navigation

- [ ] **P0** Use one ordered route definition for all widths. In compact windows, expose Today, Tasks and Journal directly, with an accessible More menu for the existing secondary destinations, notification area and theme control. Keep user-facing navigation in all four locale catalogs in `src/lib/i18n/locales/`. Preserve route-driven active state, breadcrumb destinations, deep links and the notification navigation bridge.
- [ ] **P0** In `src/app/layout.tsx` and `src/styles/design-system.css`, use available width for layout, with compact below 600 CSS px, medium 600–839 and expanded at or above 840. The wider navigation may stay a rail until there is room for the existing full sidebar. Preserve the current Windows minimum-window behavior and test the agreed desktop baseline. Use CSS breakpoints or container rules for layout. Restrict native feature decisions to capabilities and operating system.
- [ ] **P0** At small widths, use a single main scroll region with `min-width: 0`, `min-height: 0`, and content that can scroll above the system bars and the keyboard. Give primary touch targets a minimum 48 × 48 CSS px at the normal WebView scale. Let labels wrap with space for German/Spanish rather than shrinking or clipping. Keep focus visible and separate visual state from the action's accessible name.
- [ ] **P1** Extend `src/components/navigation/shell.locale.test.tsx` and add focused browser cases to the Playwright project for menu opening, route selection, closed-menu tab order, the active tab, keyboard dismissal and 320 px overflow. Verify both shell variants route to the same component. Reuse the app's test locators by role and label.

**Done when** a user reaches each pilot screen with the same destinations and account-free flow at all matrix widths, with visible focus and no clipped actions. The original desktop menu and links still work.

## 2.2 — Make native insets and Back predictable

- [ ] **P0** Inspect `MainActivity.kt` and `AndroidManifest.xml` in the Android wrapper. Keep a single owner for native insets for system bars, cutouts and IME. Validate the preview's `adjustResize` and native padding on API 35/36, in gesture and three-button navigation. If the WebView already consumes an inset, compensate at one layer. Verify a rotation and keyboard-open screenshot with a reachable submit control.
- [ ] **P0** Test Android Back in this order: close the keyboard, dismiss the open More menu or dialog, traverse the router history, then use Android's normal root behavior. Inspect Wry's built-in back handling before adding any listener. Ensure one press triggers one effect. From a task reached via Today, Back returns to the previous route without exiting or duplicating navigation.
- [ ] **P1** Verify screen-reader landmark labels, large font, TalkBack focus in dialogs, and touch targets in the Android WebView. A hardware keyboard can Tab/Shift+Tab through the menu and Escape dismisses it when supported by the existing patterns.

**Done when** navigation and keyboard dismissal work without overlap, double padding, page jumps or lost focus on the reference Android profile.
