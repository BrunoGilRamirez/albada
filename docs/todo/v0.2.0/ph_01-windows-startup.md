# PH 1 — Configurable Windows Startup

## Objective

Register installed Albada for the current Windows user's next sign-in on its first eligible launch. Settings can remove or restore the registration. Subsequent launches and upgrades preserve the user's choice.

## Starting point

`src-tauri/tauri.conf.json` bundles NSIS and MSI under `io.github.brunogilramirez.albada`.
The Rust builder lives in `src-tauri/src/lib.rs`. Settings lives in
`src/app/settings/page.tsx`. Initialize an OS preference per Windows user.
Keep it independent of `workspaces.settings_json`, SQLite migrations and
workspace backup/restore. Use synthetic accounts for installer work.

Read the [Tauri Autostart guide](https://v2.tauri.app/plugin/autostart/) and
[Windows Installer guide](https://v2.tauri.app/distribute/windows-installer/).

## Agent routing

| Subphase | Role |
| --- | --- |
| 1.1 Registration adapter | L2 |
| 1.2 Installation eligibility and marker | L2 |
| 1.3 First launch and explicit toggle | L2 |
| 1.4 Tauri commands and API | L2 |
| 1.5 Settings toggle and translations | L1 |
| 1.6 Installer lifecycle | L2 |
| 1.7 Windows acceptance and handoff | L0 |

## 1.1 — Registration adapter

> Status 2026-12-07: complete. The adapter calls `auto-launch` 0.6.1 directly
> with `WindowsEnableMode::CurrentUser`; the stock `tauri-plugin-autostart`
> builder cannot select scope and defaults to an elevation-dependent `Dynamic`
> write, which the plan authorizes replacing. The Windows target builds and only
> Rust can reach the adapter. Real registration behavior in a disposable Windows
> account is deferred to PH 1.7 and is not yet verified. See the
> [2026-12-07 changelog](../../changelog/2026-12-07.md).

**Objective.** Compile the Windows adapter with a stable registration identity and explicit current-user scope.

- [x] **P0** Add a current-user startup backend.
  - Add `auto-launch = "0.6"` under `[target.'cfg(windows)'.dependencies]` in
    `src-tauri/Cargo.toml`. The 0.6 line exposes
    `WindowsEnableMode::CurrentUser`; the `tauri-plugin-autostart` builder does
    not and its `Dynamic` default writes `HKEY_LOCAL_MACHINE` first.
  - Run `cargo check` to resolve it and review the `Cargo.lock` delta for
    `auto-launch`.
  - Review notices for new direct/transitive requirements. Avoid updating unrelated crates.
- [x] **P0** Fix the registration identity for this release line.
  - Use the entry name `Albada` explicitly. Never derive it from a label that can change.
  - Use the current installed executable resolved by the native adapter.
  - Keep startup arguments empty. Windows launches the normal Albada window.
  - Select current-user scope explicitly with `WindowsEnableMode::CurrentUser`,
    so an elevated launch cannot create a machine-wide entry. Keep the public
    commands in 1.4 unchanged.
  - Runtime verification of the current-user entry, quoting of an installed path
    containing a space, and the missing-entry versus read-failure distinction is
    an acceptance case in PH 1.7, not a build check here.
- [x] **P0** Expose the adapter as a Rust-only module.
  - Add `#[cfg(windows)] pub mod startup;` in `src-tauri/src/lib.rs`; the
    implementation lives in `src-tauri/src/startup.rs`.
  - Do not wire `tauri-plugin-autostart` and do not register a Tauri command in
    1.1; the IPC commands arrive in 1.4.
  - Leave `src-tauri/capabilities/default.json` without guest autostart permissions.
- [x] **P0** Run `cargo check --manifest-path src-tauri/Cargo.toml` on Windows.
  - Record the resolved versions, account scope and registration name:
    `auto-launch` 0.6.1, `WindowsEnableMode::CurrentUser`, name `Albada`, empty
    arguments, executable from the running process.
  - Confirmed the adapter exposes no Tauri command, so only native Rust can call it.

**Done when** the Windows target builds and only Rust can call the registration adapter.

## 1.2 — Installation eligibility and marker

> Status 2026-12-07: complete. Eligibility reads the install location that the
> generated NSIS and MSI installers already record for the current user, so no
> build-owned marker beside the executable was added. Debug builds and bare
> binaries stay unsupported. The initialized marker lives in
> `app_local_data_dir/startup-initialized-v1`, outside SQLite and workspace
> backup/restore. Installed runtime and sign-in checks remain in PH 1.6/1.7.
> See the [2026-12-07 changelog](../../changelog/2026-12-07.md).

**Objective.** Distinguish first eligible launch from an established preference.

- [x] **P0** Add one native eligibility predicate used by setup and both IPC commands.
  - Return unsupported for non-Windows and debug/development operation.
  - For installed-release detection, require the canonical running executable
    to match an installation location recorded by NSIS or MSI. Inspect the
    generated manifests before using location metadata.
  - When installer metadata is insufficient, have each installer ship the same
    build-owned installation marker beside its executable. A bare build output
    without the installer marker stays unsupported.
  - Keep path discovery and file I/O below the native command boundary.
- [x] **P0** Store a separate preference-initialized marker at
  `app.path().app_local_data_dir()?.join("startup-initialized-v1")`.
  - An existing regular file with the expected marker content means the
    default decision has been made. Missing is the only uninitialized case.
  - Use a create-new temporary sibling file, flush it and rename into place.
  - Treat unexpected marker bytes, permission errors and read errors as
    unavailable. Keep the app open and expose safe retry feedback.
  - Do not recreate the marker during workspace backup/restore.
- [x] **P0** Define the adapter interface and tested status values.

  ```rust
  #[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
  #[serde(rename_all = "snake_case")]
  pub enum StartupState {
      Enabled,
      Disabled,
      Unsupported,
  }

  pub trait StartupRegistration {
      fn is_enabled(&self) -> Result<bool, crate::error::AppError>;
      fn enable(&self) -> Result<(), crate::error::AppError>;
      fn disable(&self) -> Result<(), crate::error::AppError>;
  }
  ```

- [x] **P1** In tests point the marker store at a disposable temp directory.
  - Verify first create, second create, malformed file and injected I/O failure.
  - Spy on the adapter and assert zero writes when eligibility is false.

**Done when** development runs and loose binaries skip default registration, and the marker survives DB restore.

## 1.3 — First launch and explicit toggle

> Status 2026-12-07: implementation and fake-backed transition checks are
> complete. `StartupService` serializes initialization, status reads and
> explicit toggles; setup runs initialization after logging and handles errors
> without aborting database setup. Real registry and sign-in acceptance remains
> in PH 1.6/1.7. See the [2026-12-07 changelog](../../changelog/2026-12-07.md).

**Objective.** Implement one deterministic transition for initialization and for user actions.

- [x] **P0** Build `initialize_startup` around the registration adapter and marker.
  - Acquire the native startup-service mutex before reading either source.
  - If ineligible, return `Unsupported` without touching either store.
  - If initialized, read registration and return its state without mutating it.
  - If uninitialized, read registration. Adopt an existing valid registration.
  - If absent, enable and read back. Write the marker only after verification.
  - Propagate errors to a safe log/status. Invoke initialization after logging
    setup and handle its result without aborting the app or database setup.
- [x] **P0** Build `set_startup_enabled` on the same service and mutex.
  - Guard eligibility. Establish the initialized marker before changing
    registration, including for a user's first explicit Off action.
  - Read effective registration. Skip the OS write when it already matches.
  - Call enable or disable once, then read it again.
  - Return an I/O error if readback disagrees. A successful request returns
    the confirmed status.
  - If a registration can exist while Windows blocks execution, label the
    Settings state as registration and document how Windows policy differs.
- [x] **P0** Cover the state transitions with a fake adapter.

  | Initial state | Action | Expected writes | Returned result |
  | --- | --- | --- | --- |
  | Missing marker, entry absent | Initialize | Enable once, marker once | Enabled |
  | Missing marker, entry present | Initialize | Marker once | Enabled |
  | Marker present, entry absent | Initialize | None | Disabled |
  | Marker present, entry present | Initialize | None | Enabled |
  | Missing marker, entry absent | Off | Marker once | Disabled |
  | Marker present, entry present | Off twice | Disable once | Disabled |
  | Marker present, entry absent | On twice | Enable once | Enabled |
  | Read or marker unavailable | Initialize | None | Safe I/O error |
  | Write succeeds, readback disagrees | Toggle | Requested change once | Safe I/O error |

- [x] **P1** After a simulated failed default readback or failed marker write,
  rerun initialization. Adopt a confirmed prior registration without adding
  a second entry. Verify a read error is never treated as absent.

- [x] **P1** Add fake-backed unit cases that assert call order, not just
  final status. Give the fake an operation trace such as
  `[Read, Enable, Read, Mark]`. Read marker/error before applying a default.
  - Explicit Off trace contains `Mark` before the first `Disable`.
  - Inject an error during `Disable` and verify a subsequent
    initialization performs only a read with the marker present.
  - Inject a successful write followed by a failed readback. The returned
    value is an I/O error, and a subsequent Get returns the OS state.
  - Inject a read-only marker path and confirm zero OS writes on toggle.
  - Verify separate fake profiles do not share marker or adapter state. Real
    Windows profile isolation remains a PH 1.7 acceptance check.
- [x] **P1** Keep boot diagnostics and the registration state independent.
  In `get_startup_state` refresh the OS adapter result; an earlier failed
  initialization may be retried only through the eligible setup path or
  an explicit user toggle. Prove that repeatedly mounting Settings reads
  state without calling enable.

**Done when** default-on runs once and opening the app cannot overwrite an explicit Off.

## 1.4 — Tauri commands and API

> Status 2026-12-07: complete. Native Get/Set commands use the shared startup
> service, and the typed API validates all three states and sends one boolean
> for writes. Command handlers are registered without extending webview
> capabilities. Focused API and Rust checks passed.

**Objective.** Expose only read and boolean write operations to Settings.

- [x] **P0** Create `src-tauri/src/commands/startup.rs` and add
  `pub mod startup;` to `src-tauri/src/commands/mod.rs`.
  - Expose `get_startup_state` using the native service.
  - Expose `set_startup_enabled` with a single `enabled: bool` argument.
  - Use `Result<StartupState, AppError>` for both results. Return
    `Unsupported` for an unsupported build. Map operation errors to safe
    `AppError::io(...)` text and record only static operation names.
  - Register both command functions in `tauri::generate_handler![...]`
    beside the existing workspace settings commands.
- [x] **P0** Create `src/lib/api/startupApi.ts` using the shared `invoke`.

  ```ts
  const startupStateSchema = z.enum(["enabled", "disabled", "unsupported"]);
  export type StartupState = z.infer<typeof startupStateSchema>;

  export async function getStartupState(): Promise<StartupState> {
    return startupStateSchema.parse(await invoke("get_startup_state"));
  }

  export async function setStartupEnabled(enabled: boolean): Promise<StartupState> {
    return startupStateSchema.parse(
      await invoke("set_startup_enabled", { enabled }),
    );
  }
  ```

  - Import `z` from `zod` and `invoke` from `@/lib/tauri`.
  - Add `startupApi.test.ts`. Mock `invoke` and assert exact payload shapes,
    the three successful states, an invalid response and error propagation.
- [x] **P1** Run `npm run typecheck` and the targeted Vitest wrapper test.
  - Check `capabilities/default.json` still limits permissions to the existing list.
  - Verify that a test double can cover the API without touching real startup.

**Done when** React sends a boolean and consumes a validated registration result.

## 1.5 — Settings toggle and translations

> Status 2026-12-07: implementation and localized tests are complete. Settings
> exposes a native checkbox for **Start Albada when I sign in to Windows**;
> it refreshes on mount/focus, uses the confirmed native result, and supports
> Retry. Runtime packaged/WebView2 keyboard and sign-in acceptance remains in
> PH 1.7.

**Objective.** Render and update confirmed startup state without disturbing workspace settings.

- [x] **P0** Add `src/components/settings/StartupPreference.tsx`.
  - Mount once in `src/app/settings/page.tsx` beside `LanguageSelector`.
  - Load on mount, on focused-window refresh and after an ambiguous mutation failure.
  - Give each fetch a revision or cleanup flag and ignore obsolete responses.
  - Keep a synchronous in-flight guard for the toggle and disable it while loading
    or pending. Use the returned state after a successful write.
  - If unavailable, keep the UI actionable through Retry. Hide or disable the
    checkbox for `unsupported` with a localized explanation.
- [x] **P0** Add `settings.startup` in `src/lib/i18n/resources.ts` and all four JSON catalogs.

  | Key | English value |
  | --- | --- |
  | label | Start Albada when I sign in to Windows |
  | help | Controls Albada's startup registration for this Windows account. |
  | loading | Checking Windows startup… |
  | saving | Updating Windows startup… |
  | unsupported | Startup is available in the installed Windows app. |
  | loadFailed | Could not check Windows startup. |
  | saveFailed | Could not update Windows startup. |

  - Bind the checkbox label and description to unique IDs.
  - Use the existing form classes, `role="status"` during work and `role="alert"`
    for failures. Reuse the existing retry string if the catalog has one.
- [x] **P1** Add `StartupPreference.test.tsx` for loading, On, Off,
  unsupported, failure, retry, double click and an old read completing after save.
  - Extend `src/app/settings/settings.locale.test.tsx` for four translated labels.
  - Keep `src/app/settings/page.test.tsx` backup/restore scenarios passing.

**Done when** a keyboard user can toggle the preference and sees the confirmed result after reopening Settings.

## 1.6 — Installer lifecycle

> Status 2026-12-07: generated MSI and NSIS packages build. The generated NSIS
> uninstaller already removes the exact `Albada` Run value only outside update
> mode. The MSI now contains a deferred impersonated action conditioned on full
> uninstall and not `UPGRADINGPRODUCTCODE`; the built MSI tables confirm the
> condition and target. Actual uninstall/upgrade behavior and install-path
> quoting still require a disposable Windows profile.

**Objective.** Remove Albada's registration on full uninstall and preserve it on upgrades.

- [x] **P0** Inspect actual NSIS and WiX output against
  `src-tauri/tauri.conf.json` to identify their registration cleanup behavior.
  - If NSIS needs a hook, add `src-tauri/windows/nsis-startup-hooks.nsh` and
    reference it with `bundle.windows.nsis.installerHooks`.
  - If MSI needs a hook, add a WiX fragment using the supported config and
    validate the exact removal condition on the generated MSI.
  - Run cleanup only for full uninstall in the owning user's context.
    Target the exact current-user value from 1.1 and leave other entries intact.
- [ ] **P0** In a disposable Windows profile, confirm that a major upgrade
  running an old uninstaller does not clear an enabled entry or re-enable a
  disabled one. Full uninstall cleanup is also runtime acceptance in PH 1.7.
- [x] **P0** Build MSI and NSIS separately in the Windows test environment.
- [ ] **P0** Validate startup path quoting for an install directory containing
  a space in a disposable Windows profile (PH 1.7).
- [x] **P1** Update the Windows startup paragraph in `docs/setup.md` and
  record any installer limitation in the daily changelog.
  - Describe first eligible launch, current-user scope and the Settings path.
  - State what retaining app-local data on reinstall means for startup.

**Done when** both installer paths have a tested full-uninstall and upgrade behavior.

> Installer build and generated-package inspection are complete. Runtime
> uninstall, upgrade, path-with-space launch and sign-in behavior remain
> unverified because no disposable Windows profile is available; those cases
> stay open in PH 1.7.

## 1.7 — Windows acceptance and handoff

**Objective.** Verify startup under actual Windows sign-in and capture evidence.

- [x] **P0** Run the focused checks.

  ```powershell
  npm run typecheck
  npm run test -- startupApi StartupPreference settings.locale
  npm run rust:fmt:check
  npm run rust:clippy
  cargo test --manifest-path src-tauri/Cargo.toml startup
  npm run tauri build
  ```

- [ ] **P0** In a disposable Windows test profile, verify the registration
  adapter's current-user scope directly. Still required; not yet run.
  - Enable startup and confirm exactly one `HKEY_CURRENT_USER\...\Run` value
    named `Albada`.
  - Confirm no `HKEY_LOCAL_MACHINE\...\Run` value was created.
  - Install under a directory whose path contains a space and confirm Windows
    launches the installed executable through the quoted path.
  - Confirm a read failure is reported separately from a missing entry.
  - Record the profile, hive, value name and command string.

- [ ] **P0** Repeat the following cases separately with NSIS and MSI snapshots.
  1. In a clean Windows user account, install the bundle and launch Albada.
  2. Open Settings and verify On. Confirm exactly one registration.
  3. Sign out and back in. Verify the installed Albada window opens.
  4. Turn Off, exit and reopen manually. Confirm it stays Off.
  5. Sign out and back in. Verify Albada does not open.
  6. Turn On and repeat sign-in. Confirm one valid registration.
  7. Upgrade a synthetic `0.1.1` fixture. Verify default-on once.
  8. Upgrade again after choosing Off. Verify Off survives.
  9. Uninstall while On and verify only Albada's entry is removed.
  10. Reinstall with retained marker. Verify the resulting state matches Windows.
- [ ] **P0** Run `tauri dev` in an isolated account and verify no entry or marker.
  Record actual installer, runtime, test case outcome and first unchecked item.

**Done when** the package lifecycle passes and the roadmap points to PH 2.1.
