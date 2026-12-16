# PH 5 — Packaging and cross-platform acceptance

## Objective

Make Android preview validation repeatable and capture evidence for deciding whether to integrate it into the product.

## Starting point

Complete PH 1–4. Use the [device matrix](device-matrix.md) to distinguish AVD/browser coverage from physical devices. The original preview passed a native Android 15 airplane-mode smoke. The earlier desktop E2E stopped at a stale block fixture and the format check flagged a Markdown selection test. Reproduce any inherited failure against the implementation base before attributing it to Android.

## 5.1 — Verify developer and CI paths

- [ ] **P0** Add an Android build workflow under `.github/workflows/android-preview.yml` for PR checks or manual artifact generation as appropriate. Reuse `package-lock.json`, `Cargo.lock`, the wrapper, SDK versions and documented Rust target. Cache SDK/Rust artifacts with versioned keys without caching private data. Run a signed debug APK for ARM64. Use an x86_64 build only as required for emulators that cannot translate ARM64. Keep the Windows workflow independent and unchanged unless a measured regression calls for a fix.
- [ ] **P0** Before integration run `npm run typecheck`, `npm run lint`, `npm run test`, `npm run format:check`, `npm run test:e2e`, `npm run rust:fmt:check`, `npm run rust:clippy`, `cargo test --locked --manifest-path src-tauri/Cargo.toml`, `npm run build`, Windows packaging and Android packaging. Record actual pass/fail output for each. Resolve new regressions within scope and record unrelated baseline failures with reproducer and owner.
- [ ] **P1** Publish no release from the preview build workflow. Retain only the requested CI artifact and checksum with source revision. Write targeted setup and smoke instructions in `docs/setup.md`; update `docs/architecture.md` and the README platform description once the product support boundary changes, with maintainer approval.

**Done when** the same source revision builds the Windows installer and a traceable Android preview APK independently, with reproducible setup and a documented test record.

## 5.2 — Run the acceptance matrix and hand off

- [ ] **P0** On clean install in airplane mode, open Today, create a standalone task, select it in the planning ritual, complete it from Today, then save a journal entry with synthetic Markdown. Force-stop, reopen offline, and verify the exact task status and journal body through the lists. On a same-signature upgrade repeat the persistence check, starting from already-seeded synthetic records. Use ADB only on the designated test device or emulator.
- [ ] **P0** Execute the browser widths and two Android API profiles. Add a Pixel 10 physical or reference AVD run, both OEM phone targets when available, and both tablet form factors. Record `PASS`, `FAIL` or `NOT RUN` per row and mode. Add screenshots free of personal records and include model, variant, API, WebView version, actual viewport, font scale, orientation and APK SHA-256. For each blocked hardware slot, name the device or approved alternate required and preserve the open gate.
- [ ] **P0** Apply Windows regression smoke to Today, task create/complete and journal save using the same shared source. Verify navigation, locale, spellcheck/editor behavior and the normal desktop startup/conflicts raised by the integration branch.
- [ ] **P1** Record the result and next open checklist item in `docs/changelog/YYYY-MM-DD.md`. Hand the maintainer the APK, evidence table and known limitations for integration review. Keep publication and additional platform scope as separate owner decisions.

**Done when** each acceptance result is traceable to its revision and device, open physical checks remain explicit, and the maintainer can review integration independently of any release.
