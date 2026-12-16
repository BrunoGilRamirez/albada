# Albada Development TODO

This index tracks versioned product work. Phase files are execution checklists;
historical decisions belong in [`docs/changelog/`](../changelog/).

## Current version

- Current application line: `0.1.1` (the package and Tauri manifests agree).
- Planned version: [`0.2.0`](./v0.2.0/README.md).
- Required platforms for 0.2.0 are Windows and Android.
- [Android PH 1.1](features/android-optimization/ph_01-android-build.md) starts
  from the integrated source. Track [all five phases](features/android-optimization/README.md)
  separately from desktop numbering. [Scope decision](../changelog/2026-12-16.md).
- Next Windows execution step: [PH 1.7 Windows acceptance and handoff](./v0.2.0/ph_01-windows-startup.md).
  PH 1 implementation includes the Settings On/Off control, installer builds
  and package inspection. Disposable-user installer, sign-in, upgrade and
  uninstall checks remain outstanding. Later-phase work already present in the
  tree is recorded in the changelog and is not the next execution step.
- [2026-12-16 implementation audit](../changelog/2026-12-16.md) covers PH 1–5.
  PH 5.1 is the latest completed persistence step. PH 5.2 is pending.
- Latest planning handoff: [2026-12-15 changelog](../changelog/2026-12-15.md).
  Collections product direction is recorded; final model and clinical review
  remain open. PH 8 adds local multimedia and executes before PH 7. These planning
  additions do not change the outstanding PH 1.7 execution checkpoint.
  PH 9 adds shared emotion/mood suggestions before Collections while preserving
  current data contracts and user-selected wording across interface languages.

## Version index

- [`v0.2.0 — Windows and Android`](./v0.2.0/README.md)

## Working rules

- `[ ]` means pending and `[x]` means complete.
- Each phase and subphase starts with an objective and a verifiable result.
- Keep implementation detail in the smallest useful phase file; do not turn a
  phase into a decision archive.
- Record decisions, scope changes, PR outcomes, merge outcomes, and session
  handoffs in the dated product changelog on each day worked. Include the phase
  IDs, verification results and the next unchecked step.
- A later session resumes from the unchecked boxes, this index, and the latest
  relevant changelog entry.

## Legend

- **P0** — required for the version or a safety/privacy invariant.
- **P1** — required for a complete, maintainable feature.
- **P2** — useful polish that may be deferred without changing the contract.
