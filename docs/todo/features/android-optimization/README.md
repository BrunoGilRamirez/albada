# Android adaptive layout

This execution plan covers the local-first Android experience for Today, tasks and journal before Collections implementation. It uses the existing Tauri 2 app, React routes, Rust commands and SQLite migrations. Android is a required [0.2.0 release target](../../v0.2.0/README.md). Android PH 1–5 cover integration. [Version PH 7](../../v0.2.0/ph_07-verification-and-release.md) covers final signing, acceptance and distribution. The implementing agent delivers each slice and records evidence. The supervising agent checks the exit conditions and reviews regressions before the next phase. The maintainer owns scope and release decisions.

## Order

1. [PH 1 — Android build and platform boundaries](ph_01-android-build.md)
2. [PH 2 — Responsive shell and navigation](ph_02-adaptive-shell.md)
3. [PH 3 — Phone workflows and editor](ph_03-phone-workflows.md)
4. [PH 4 — Tablets and resizable windows](ph_04-tablets.md)
5. [PH 5 — Packaging and cross-platform acceptance](ph_05-acceptance.md)

Use the [Mexico device evidence and test matrix](device-matrix.md) for coverage. Review the [dated decision and handoff](../../../changelog/2026-12-15-android-optimization.md) before starting. Every checkbox describes future implementation unless completion evidence is recorded alongside it.

## Scope and starting points

- Use the integrated Albada source as the implementation base. At planning time, `feature/v0.2.0-windows-startup` contains v0.2.0 work committed at 891edd8, including Collections planning and Windows startup, on top of `d168503`. The separate `feature/android-preview` branch preserves the isolated Android build and responsive experiment from that base. Review its diff before selectively integrating it. If the v0.2.0 branch has yet to land, use the prototype only to validate tools. Reconcile the implementation with the integrated app before opening the product PR.
- Keep the existing business actions, route destinations, localized vocabulary, Markdown source and privacy boundaries. Android installations open their own SQLite database in private app storage. Each installation remains local.
- The pilot acceptance flow is Today → create standalone task → select it in the planning ritual → complete it on Today → create a journal entry → close and reopen in airplane mode. A tablet runs the same flow in portrait, landscape and a narrow multi-window size.
- Synchronization, iOS, new functionality for Collections, remote notifications, and parity work on export/import, backup UI or desktop-only OS preferences are outside this plan. Give unavailable platform actions an appropriate existing error or omit their control on Android if the implementation touches that surface.
- Use locally signed debug APKs for testing. Store physical devices, Android version, WebView version, window size, install mode and exact commit with every acceptance result. The distribution channel and signing arrangements still require maintainer selection, and real-device approval remains pending when a referenced OEM device is unavailable.
