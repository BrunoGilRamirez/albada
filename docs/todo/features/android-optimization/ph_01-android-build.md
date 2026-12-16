# PH 1 — Android build and platform boundaries

## Objective

Reproduce the preview from the integrated Albada app and make the Android toolchain available to any implementer. Establish exactly one native owner for the local database.

## Starting point

The prototype branch supplies the Android wrapper under `src-tauri/gen/android/` and a small responsive experiment. Its APK completed the offline journey in the prior session using debug signing and ARM64. The current app uses Tauri 2, Vite and bundled SQLite. Review `src-tauri/src/lib.rs`, `src-tauri/src/db/path.rs`, `src-tauri/src/state.rs`, the versioned `src-tauri/migrations/` and `src-tauri/capabilities/default.json` before editing. [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/#android)

## 1.1 — Integrate the Android packaging baseline

- [ ] **P0** Compare `feature/android-preview` with the implementation base. Bring over the wrapper, launcher assets, Gradle descriptors and the `MainActivity.kt`/manifest adjustments under `src-tauri/gen/android/`. Use the Gradle wrapper's pinned distribution and the prototype's compile and target SDK 36 and min SDK 24 as the starting build settings. Keep the Android config under `src-tauri/tauri.android.conf.json` only where a Tauri setting needs a platform override. Preserve app ID `io.github.brunogilramirez.albada` for test APK upgrades with the same key.
- [ ] **P0** Update `docs/setup.md` with package names, JDK, NDK, Android SDK environment variables, `rustup target add aarch64-linux-android x86_64-linux-android`, existing Android-project open path and debug APK command. Existing generated `tauri.settings.gradle`, SDK metadata, `local.properties`, Gradle caches, debug keystores, binaries, SDKs and APKs belong outside version control.
- [ ] **P0** Run `npm ci` and `npm run tauri android build -- --ci --debug --target aarch64 --apk` against a clean checkout after integration. On Windows, first verify normal user symlink access. If Tauri builds the ELF but fails at its JNI symlink step, copy the freshly compiled `libalbada_lib.so` into `app/src/main/jniLibs/arm64-v8a/` and run from the Gradle root `gradlew.bat :app:assembleArm64Debug -x :app:rustBuildArm64Debug`. Verify the copy hash and later APK native library. Use ordinary developer privileges or a Linux runner for the canonical CI build.
  - After relocating an SDK, if Gradle reports an `android.jar` under the old SDK path, run the packaging command with `--no-daemon --no-configuration-cache --no-build-cache --rerun-tasks` once against the canonical SDK. The isolated preview built successfully through this path.
- [ ] **P1** Check `aapt2 dump badging`, merged manifest and `apksigner verify`. Confirm application ID, target/min SDK, `arm64-v8a`, debug signing and embedded resource startup with Wi-Fi and mobile data disabled. Record the version and revision without incrementing them in this phase.

**Done when** a clean Android checkout emits and installs a signed debug APK and reaches Today offline. Verify the Windows build with the same shared source.

## 1.2 — Verify native boundaries on first launch

- [ ] **P0** Trace `run` and `database_path` to `Db::open`; use the same migrate–open–manage sequence for Android. Run clean-install and same-signature upgrade with synthetic data. Compare task/journal identifiers and Markdown before and after upgrade. Fix only mobile build glue if compilation exposes a Windows-only dependency. Put OS decisions below the command boundary. Preserve the schema and public migrations.
- [ ] **P0** Keep `android:allowBackup="false"` in the generated manifest and verify the merged value. Inspect `src/main.tsx` and `src/lib/notifications/deliveryLoop.ts` for first-launch prompts and desktop registration, and `src-tauri/src/startup.rs` plus `src/app/settings/page.tsx` for Windows-only capabilities. Keep Today, Tasks and Journal usable when OS permission is declined, the Windows startup service is unavailable or the Android locale plugin returns a fallback. A branch-visible permission error must degrade to an inline state without blocking the shared routes. Preserve desktop notification consent behavior. If data extraction policy requires an OEM-specific rule, document the actual OS/device behavior separately from the core offline flow.
- [ ] **P1** Verify declared Tauri capabilities for the three routes with actual IPC in a WebView. Reuse typed wrappers and existing security scopes. Limit any extra mobile permission to the exact action required. Keep the SQLite sandbox private.

**Done when** Android opens with an empty database and a preserved synthetic database after update. The app starts and the three routes work offline even with optional notification permission declined.
