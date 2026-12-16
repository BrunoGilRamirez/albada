//! Windows startup registration adapter, installation eligibility, and the
//! preference-initialized marker.
//!
//! The registration identity is fixed for the 0.2.0 release line: the `Run`
//! value is named `Albada` and startup arguments stay empty so Windows launches
//! the normal Albada window. The adapter resolves the running executable and
//! always selects the current user's registry scope, so an elevated launch
//! cannot create a machine-wide entry.
//!
//! Eligibility is derived from the installer metadata that the generated NSIS
//! and MSI bundles already record for the current user. A bare build output is
//! therefore ineligible. The preference-initialized marker lives under the
//! application-local data directory and is independent of SQLite and workspace
//! backup/restore.
//!
//! Only native Rust can reach this module: it exposes no Tauri command, and
//! `src-tauri/capabilities/default.json` grants the webview no autostart
//! permission.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use crate::error::AppError;

/// Fixed per-user registration name for this release line.
///
/// It must never be derived from a window label, the package name, or the
/// application version.
pub const REGISTRATION_NAME: &str = "Albada";

/// File name of the preference-initialized marker inside the application-local
/// data directory.
pub const STARTUP_MARKER_FILE: &str = "startup-initialized-v1";

/// Confirmed startup registration status exchanged across the command boundary.
///
/// `Enabled` means the per-user startup registration exists. Windows policy can
/// still block or ignore that registration at sign-in, so the Settings UI must
/// present this as the registration state, not as proof that Albada will launch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StartupState {
    Enabled,
    Disabled,
    Unsupported,
}

/// Native adapter interface used by first launch and the explicit toggle.
pub trait StartupRegistration {
    fn is_enabled(&self) -> Result<bool, AppError>;
    fn enable(&self) -> Result<(), AppError>;
    fn disable(&self) -> Result<(), AppError>;
}

/// Preference-initialized marker seam used by [`StartupService`].
///
/// Kept separate from [`InitializedMarker`] so tests can inject read/write
/// failures and assert the relative order of marker and adapter operations.
/// The production implementation delegates to [`InitializedMarker`].
pub trait StartupMarker {
    fn is_initialized(&self) -> Result<bool, AppError>;
    fn mark_initialized(&self) -> Result<(), AppError>;
}

/// Exact bytes expected inside the preference-initialized marker.
///
/// Kept private so callers cannot depend on the literal content; only the
/// presence of a regular file with exactly these bytes means the default
/// decision has been made.
const MARKER_CONTENT: &[u8] = b"albada startup preference initialized (v1)\n";

/// Reports whether default registration may run in this process.
///
/// Debug/development builds and loose (non-installed) binaries stay
/// unsupported so a `cargo run` never writes the current user's startup entry.
pub fn is_eligible() -> bool {
    is_supported_installation(cfg!(debug_assertions), installed_executable_matches())
}

/// Pure eligibility rule, separated so it can be tested without touching the
/// real registry or file system.
fn is_supported_installation(debug: bool, installed: bool) -> bool {
    !debug && installed
}

/// Reads the current registration and maps it to a public state.
///
/// An ineligible build returns [`StartupState::Unsupported`] without touching
/// the adapter at all.
pub fn registration_state<R: StartupRegistration>(
    registration: &R,
) -> Result<StartupState, AppError> {
    registration_state_for(is_eligible(), registration)
}

/// Eligibility-aware implementation shared by the public function and tests.
fn registration_state_for<R: StartupRegistration>(
    eligible: bool,
    registration: &R,
) -> Result<StartupState, AppError> {
    if !eligible {
        return Ok(StartupState::Unsupported);
    }
    if registration.is_enabled()? {
        Ok(StartupState::Enabled)
    } else {
        Ok(StartupState::Disabled)
    }
}

/// Returns true only when the canonical running executable is located directly
/// inside an installation directory recorded by NSIS or MSI.
///
/// Registry read failures mean ineligible, not an error. Paths are never
/// logged.
#[cfg(windows)]
fn installed_executable_matches() -> bool {
    let Ok(executable) = std::env::current_exe() else {
        return false;
    };
    let Ok(executable) = executable.canonicalize() else {
        return false;
    };
    installation_matches(&executable, &recorded_install_locations())
}

#[cfg(not(windows))]
fn installed_executable_matches() -> bool {
    false
}

/// Collects non-empty install locations recorded by either installer.
///
/// Each read/enumeration failure is tolerated: a missing or unreadable source
/// simply contributes no candidates.
#[cfg(windows)]
fn recorded_install_locations() -> Vec<PathBuf> {
    let mut locations = Vec::new();
    collect_uninstall_locations(
        windows_registry::CURRENT_USER,
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
        &mut locations,
    );
    collect_uninstall_locations(
        windows_registry::LOCAL_MACHINE,
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
        &mut locations,
    );
    collect_uninstall_locations(
        windows_registry::LOCAL_MACHINE,
        r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
        &mut locations,
    );
    collect_manufacturer_location(&mut locations);
    locations
}

/// Enumerates an uninstall root and collects `InstallLocation` from entries
/// whose `DisplayName` is Albada.
#[cfg(windows)]
fn collect_uninstall_locations(root: &windows_registry::Key, path: &str, out: &mut Vec<PathBuf>) {
    let Ok(key) = root.open(path) else {
        return;
    };
    let Ok(subkeys) = key.keys() else {
        return;
    };
    for name in subkeys {
        let Ok(entry) = key.open(&name) else {
            continue;
        };
        let Ok(display_name) = entry.get_string("DisplayName") else {
            continue;
        };
        if display_name.trim().eq_ignore_ascii_case(REGISTRATION_NAME) {
            if let Ok(location) = entry.get_string("InstallLocation") {
                push_normalized(&location, out);
            }
        }
    }
}

/// Fallback: MSI records `HKCU\Software\github\Albada` with a default value
/// (or `InstallDir`). Either may be absent or empty, so both are tolerated.
#[cfg(windows)]
fn collect_manufacturer_location(out: &mut Vec<PathBuf>) {
    let Ok(key) = windows_registry::CURRENT_USER.open(r"Software\github\Albada") else {
        return;
    };
    for name in ["", "InstallDir"] {
        if let Ok(value) = key.get_string(name) {
            push_normalized(&value, out);
        }
    }
}

#[cfg(windows)]
fn push_normalized(value: &str, out: &mut Vec<PathBuf>) {
    if let Some(path) = normalize_recorded_location(value) {
        out.push(path);
    }
}

/// Normalizes a recorded installer value: trim, strip one surrounding quote
/// pair, trim again, and reject empty values.
#[cfg(any(windows, test))]
fn normalize_recorded_location(value: &str) -> Option<PathBuf> {
    let trimmed = value.trim();
    let unquoted = strip_surrounding_quotes(trimmed).trim();
    if unquoted.is_empty() {
        None
    } else {
        Some(PathBuf::from(unquoted))
    }
}

/// Removes exactly one surrounding pair of double quotes, if present.
#[cfg(any(windows, test))]
fn strip_surrounding_quotes(value: &str) -> &str {
    let bytes = value.as_bytes();
    if bytes.len() >= 2 && bytes[0] == b'"' && bytes[bytes.len() - 1] == b'"' {
        &value[1..value.len() - 1]
    } else {
        value
    }
}

/// Compares the canonical executable parent directory with the canonical
/// recorded locations, ignoring empty or uncanonicalizable candidates.
#[cfg(any(windows, test))]
fn installation_matches(executable: &Path, recorded: &[PathBuf]) -> bool {
    let Some(parent) = executable.parent() else {
        return false;
    };
    let Ok(parent) = parent.canonicalize() else {
        return false;
    };
    recorded.iter().any(|location| {
        !location.as_os_str().is_empty()
            && matches!(location.canonicalize(), Ok(candidate) if candidate == parent)
    })
}

/// Preference-initialized marker backed by a single file path.
///
/// The path is normally `app_local_data_dir()/startup-initialized-v1`; tests
/// point it at a disposable directory.
pub struct InitializedMarker {
    path: PathBuf,
}

impl InitializedMarker {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Resolves the marker location from the application handle.
    pub fn for_app(app: &tauri::AppHandle) -> Result<Self, AppError> {
        use tauri::Manager;

        let directory = app.path().app_local_data_dir()?;
        Ok(Self::new(directory.join(STARTUP_MARKER_FILE)))
    }

    /// Reports whether the marker exists with the exact expected content.
    ///
    /// A missing file is the only `Ok(false)` case. A directory, symlink,
    /// unexpected bytes, or any read/permission error is returned as an error.
    pub fn is_initialized(&self) -> Result<bool, AppError> {
        match std::fs::symlink_metadata(&self.path) {
            Ok(metadata) => {
                if !metadata.file_type().is_file() {
                    return Err(marker_error("inspect"));
                }
                let bytes = std::fs::read(&self.path).map_err(|_| marker_error("read"))?;
                if bytes == MARKER_CONTENT {
                    Ok(true)
                } else {
                    Err(marker_error("read"))
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(_) => Err(marker_error("inspect")),
        }
    }

    /// Writes the marker atomically, leaving no partial file and no temp litter.
    ///
    /// An existing valid marker is left untouched. A malformed marker is never
    /// overwritten; it surfaces as an error instead.
    pub fn mark_initialized(&self) -> Result<(), AppError> {
        if self.is_initialized()? {
            return Ok(());
        }

        let parent = match self.path.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent,
            _ => return Err(marker_error("write")),
        };
        std::fs::create_dir_all(parent).map_err(|_| marker_error("write"))?;

        let temp_path = temp_sibling(&self.path, parent);
        let guard = TempGuard::new(temp_path.clone());

        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)
            .map_err(|_| marker_error("write"))?;
        file.write_all(MARKER_CONTENT)
            .map_err(|_| marker_error("write"))?;
        file.flush().map_err(|_| marker_error("write"))?;
        file.sync_all().map_err(|_| marker_error("write"))?;
        drop(file);

        if std::fs::rename(&temp_path, &self.path).is_err() {
            // A concurrent writer may have produced a valid marker first. The
            // temp sibling is removed by the guard either way.
            drop(guard);
            if matches!(self.is_initialized(), Ok(true)) {
                return Ok(());
            }
            return Err(marker_error("commit"));
        }
        guard.disarm();
        Ok(())
    }
}

impl StartupMarker for InitializedMarker {
    fn is_initialized(&self) -> Result<bool, AppError> {
        InitializedMarker::is_initialized(self)
    }

    fn mark_initialized(&self) -> Result<(), AppError> {
        InitializedMarker::mark_initialized(self)
    }
}

/// Serialized first-launch default and explicit-toggle transitions.
///
/// Every method acquires the service mutex before reading the marker or the
/// registration adapter, so a first-launch initialization cannot interleave
/// with a user toggle. An ineligible build returns [`StartupState::Unsupported`]
/// without touching either store.
///
/// `Enabled` means the per-user registration exists; Windows policy can still
/// block execution at sign-in, so callers must treat the state as a
/// registration status rather than proof of launch.
pub struct StartupService {
    eligible: bool,
    registration: Box<dyn StartupRegistration + Send + Sync>,
    marker: Box<dyn StartupMarker + Send + Sync>,
    lock: Mutex<()>,
}

impl StartupService {
    pub fn new(
        eligible: bool,
        registration: impl StartupRegistration + Send + Sync + 'static,
        marker: impl StartupMarker + Send + Sync + 'static,
    ) -> Self {
        Self {
            eligible,
            registration: Box::new(registration),
            marker: Box::new(marker),
            lock: Mutex::new(()),
        }
    }

    /// Reads the current registration without the marker and without writing.
    ///
    /// This is the fresh-read path for repeatedly mounting Settings: it cannot
    /// enable or disable the registration, and an earlier failed initialization
    /// is neither cached nor replayed here.
    pub fn get_startup_state(&self) -> Result<StartupState, AppError> {
        let _guard = self.lock();
        if !self.eligible {
            return Ok(StartupState::Unsupported);
        }
        self.read_state()
    }

    /// Applies the first-launch default exactly once.
    ///
    /// The marker is written only after a confirmed registration. A failed
    /// enable or readback leaves the marker unset, so a later call can retry or
    /// adopt a registration that is already present without enabling again.
    pub fn initialize_startup(&self) -> Result<StartupState, AppError> {
        let _guard = self.lock();
        if !self.eligible {
            return Ok(StartupState::Unsupported);
        }

        // The marker is authoritative: an unavailable marker is an error, not
        // an uninitialized preference.
        if self.marker.is_initialized()? {
            return self.read_state();
        }

        if self.registration.is_enabled()? {
            // Adopt the already-valid registration without mutating it.
            self.marker.mark_initialized()?;
            return Ok(StartupState::Enabled);
        }

        self.registration.enable()?;
        if !self.registration.is_enabled()? {
            return Err(startup_io_error("default registration not confirmed"));
        }
        self.marker.mark_initialized()?;
        Ok(StartupState::Enabled)
    }

    /// Applies an explicit user choice and returns the confirmed state.
    ///
    /// The marker is established before any registration change, including a
    /// first explicit Off, so the default decision can never later overwrite an
    /// explicit choice.
    pub fn set_startup_enabled(&self, enabled: bool) -> Result<StartupState, AppError> {
        let _guard = self.lock();
        if !self.eligible {
            return Ok(StartupState::Unsupported);
        }

        if !self.marker.is_initialized()? {
            self.marker.mark_initialized()?;
        }

        if self.registration.is_enabled()? == enabled {
            return Ok(state_for(enabled));
        }

        if enabled {
            self.registration.enable()?;
        } else {
            self.registration.disable()?;
        }

        if self.registration.is_enabled()? != enabled {
            return Err(startup_io_error("registration change not confirmed"));
        }
        Ok(state_for(enabled))
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, ()> {
        self.lock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn read_state(&self) -> Result<StartupState, AppError> {
        Ok(state_for(self.registration.is_enabled()?))
    }
}

fn state_for(enabled: bool) -> StartupState {
    if enabled {
        StartupState::Enabled
    } else {
        StartupState::Disabled
    }
}

/// Maps a service-level failure to a safe error. Only a static operation name
/// is logged; registration contents and paths stay out of messages and logs.
fn startup_io_error(operation: &'static str) -> AppError {
    log::error!("Startup service failed: {operation}");
    AppError::io("Windows startup could not be confirmed.")
}

/// Builds the native startup service for the running application.
///
/// The marker lives under the application-local data directory and the adapter
/// resolves the fixed per-user registration. Debug and loose builds are
/// ineligible, so the setup path returns [`StartupState::Unsupported`] without
/// touching the real registry or marker.
pub fn native_service(app: &tauri::AppHandle) -> Result<StartupService, AppError> {
    let marker = InitializedMarker::for_app(app)?;
    let eligible = is_eligible();

    #[cfg(windows)]
    let service = StartupService::new(eligible, WindowsStartupRegistration, marker);
    #[cfg(not(windows))]
    let service = StartupService::new(eligible, UnsupportedRegistration, marker);

    Ok(service)
}

/// Non-Windows placeholder adapter. Eligibility is always false there, so the
/// service returns [`StartupState::Unsupported`] before reaching these methods.
#[cfg(not(windows))]
struct UnsupportedRegistration;

#[cfg(not(windows))]
impl StartupRegistration for UnsupportedRegistration {
    fn is_enabled(&self) -> Result<bool, AppError> {
        Err(unsupported_registration())
    }

    fn enable(&self) -> Result<(), AppError> {
        Err(unsupported_registration())
    }

    fn disable(&self) -> Result<(), AppError> {
        Err(unsupported_registration())
    }
}

#[cfg(not(windows))]
fn unsupported_registration() -> AppError {
    AppError::io("Windows startup registration is only available on Windows.")
}

/// Returns a unique, same-directory sibling path for the create-new temp file.
fn temp_sibling(path: &Path, parent: &Path) -> PathBuf {
    static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

    let unique = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    parent.join(format!(".{name}.{}.{unique}.tmp", std::process::id()))
}

/// Removes the temp sibling on any early return unless explicitly disarmed.
struct TempGuard {
    path: PathBuf,
    armed: bool,
}

impl TempGuard {
    fn new(path: PathBuf) -> Self {
        Self { path, armed: true }
    }

    fn disarm(mut self) {
        self.armed = false;
    }
}

impl Drop for TempGuard {
    fn drop(&mut self) {
        if self.armed {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// Maps a marker failure to a safe error. Only the static operation name is
/// logged; file paths stay out of messages and logs.
fn marker_error(operation: &'static str) -> AppError {
    log::error!("Startup preference marker {operation} failed");
    AppError::io("The startup preference marker could not be read or written.")
}

#[cfg(windows)]
pub use windows_impl::WindowsStartupRegistration;

#[cfg(windows)]
mod windows_impl {
    use auto_launch::{AutoLaunch, WindowsEnableMode};

    use crate::error::AppError;

    use super::{StartupRegistration, REGISTRATION_NAME};

    /// Native adapter for Albada's Windows startup registration.
    pub struct WindowsStartupRegistration;

    impl StartupRegistration for WindowsStartupRegistration {
        /// Reports whether this user's startup registration is active.
        fn is_enabled(&self) -> Result<bool, AppError> {
            registration()?
                .is_enabled()
                .map_err(|_| operation_failed("read"))
        }

        /// Registers the running executable for the current user.
        fn enable(&self) -> Result<(), AppError> {
            registration()?
                .enable()
                .map_err(|_| operation_failed("enable"))
        }

        /// Removes the current user's startup registration.
        fn disable(&self) -> Result<(), AppError> {
            registration()?
                .disable()
                .map_err(|_| operation_failed("disable"))
        }
    }

    fn registration() -> Result<AutoLaunch, AppError> {
        let executable = std::env::current_exe().map_err(|_| operation_failed("resolve"))?;
        let executable = executable
            .to_str()
            .ok_or_else(|| operation_failed("resolve"))?;
        Ok(registration_from(executable))
    }

    /// Builds the registration for an executable path without touching the
    /// registry. Kept separate so the fixed identity is testable.
    fn registration_from(executable: &str) -> AutoLaunch {
        AutoLaunch::new(
            REGISTRATION_NAME,
            executable,
            WindowsEnableMode::CurrentUser,
            &[] as &[&str],
        )
    }

    /// Maps a backend failure to a safe error. Only the static operation name
    /// is logged; paths and registry contents stay out of messages and logs.
    fn operation_failed(operation: &'static str) -> AppError {
        log::error!("Windows startup registration {operation} failed");
        AppError::io("Windows startup registration could not be completed.")
    }

    #[cfg(test)]
    mod tests {
        use super::registration_from;

        #[test]
        fn registration_identity_is_fixed() {
            let registration = registration_from(r"C:\Program Files\Albada\albada.exe");
            assert_eq!(registration.get_app_name(), "Albada");
            assert_eq!(
                registration.get_app_path(),
                r"C:\Program Files\Albada\albada.exe"
            );
            assert!(registration.get_args().is_empty());
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};

    use crate::error::ErrorCode;

    use super::*;

    /// Disposable temp directory removed on drop. Unique per process and test.
    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(label: &str) -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);

            let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "albada-startup-test-{}-{}-{}",
                std::process::id(),
                unique,
                label
            ));
            std::fs::create_dir_all(&path).expect("create temp dir");
            Self { path }
        }

        fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    /// Fake adapter recording every operation it receives.
    struct SpyRegistration {
        enabled: bool,
        trace: RefCell<Vec<&'static str>>,
    }

    impl SpyRegistration {
        fn new(enabled: bool) -> Self {
            Self {
                enabled,
                trace: RefCell::new(Vec::new()),
            }
        }

        fn trace(&self) -> Vec<&'static str> {
            self.trace.borrow().clone()
        }
    }

    impl StartupRegistration for SpyRegistration {
        fn is_enabled(&self) -> Result<bool, AppError> {
            self.trace.borrow_mut().push("read");
            Ok(self.enabled)
        }

        fn enable(&self) -> Result<(), AppError> {
            self.trace.borrow_mut().push("enable");
            Ok(())
        }

        fn disable(&self) -> Result<(), AppError> {
            self.trace.borrow_mut().push("disable");
            Ok(())
        }
    }

    fn marker_in(dir: &TempDir) -> InitializedMarker {
        InitializedMarker::new(dir.path().join(STARTUP_MARKER_FILE))
    }

    #[test]
    fn marker_first_create_writes_expected_content() {
        let dir = TempDir::new("first-create");
        let marker = marker_in(&dir);

        assert!(!marker.is_initialized().expect("missing marker"));
        marker.mark_initialized().expect("create marker");
        assert!(marker.is_initialized().expect("marker present"));
        assert_eq!(
            std::fs::read(dir.path().join(STARTUP_MARKER_FILE)).expect("read marker"),
            MARKER_CONTENT
        );
    }

    #[test]
    fn marker_repeated_create_is_idempotent() {
        let dir = TempDir::new("repeat-create");
        let marker = marker_in(&dir);

        marker.mark_initialized().expect("first create");
        let first = std::fs::read(dir.path().join(STARTUP_MARKER_FILE)).expect("read marker");
        marker.mark_initialized().expect("second create");
        let second = std::fs::read(dir.path().join(STARTUP_MARKER_FILE)).expect("read marker");

        assert_eq!(first, second);
        assert_eq!(second, MARKER_CONTENT);
    }

    #[test]
    fn malformed_marker_is_error_and_not_overwritten() {
        let dir = TempDir::new("malformed");
        let path = dir.path().join(STARTUP_MARKER_FILE);
        std::fs::write(&path, b"not the expected marker").expect("seed malformed marker");
        let marker = InitializedMarker::new(path.clone());

        assert!(marker.is_initialized().is_err());
        assert!(marker.mark_initialized().is_err());
        assert_eq!(
            std::fs::read(&path).expect("read marker"),
            b"not the expected marker"
        );
    }

    #[test]
    fn marker_path_directory_is_error() {
        let dir = TempDir::new("directory");
        let path = dir.path().join(STARTUP_MARKER_FILE);
        std::fs::create_dir(&path).expect("create directory at marker path");
        let marker = InitializedMarker::new(path);

        assert!(marker.is_initialized().is_err());
        assert!(marker.mark_initialized().is_err());
    }

    #[test]
    fn missing_marker_and_parent_is_uninitialized() {
        let dir = TempDir::new("missing");
        let marker = InitializedMarker::new(dir.path().join("nested").join(STARTUP_MARKER_FILE));

        assert!(!marker.is_initialized().expect("missing marker"));
    }

    #[test]
    fn unwritable_parent_fails_without_temp_litter() {
        let dir = TempDir::new("unwritable");
        let blocking_file = dir.path().join("blocking");
        std::fs::write(&blocking_file, b"x").expect("seed blocking file");
        let marker = InitializedMarker::new(blocking_file.join(STARTUP_MARKER_FILE));

        assert!(marker.mark_initialized().is_err());

        let entries: Vec<_> = std::fs::read_dir(dir.path())
            .expect("list temp dir")
            .collect::<Result<_, _>>()
            .expect("read entries");
        assert_eq!(entries.len(), 1, "no temp litter should remain");
    }

    #[test]
    fn ineligible_build_skips_adapter_entirely() {
        let fake = SpyRegistration::new(true);
        let state = registration_state_for(false, &fake).expect("unsupported state");

        assert_eq!(state, StartupState::Unsupported);
        assert!(fake.trace().is_empty(), "no reads, enables, or disables");
    }

    #[test]
    fn eligible_build_reads_once_and_reports_state() {
        let enabled = SpyRegistration::new(true);
        assert_eq!(
            registration_state_for(true, &enabled).expect("enabled state"),
            StartupState::Enabled
        );
        assert_eq!(enabled.trace(), vec!["read"]);

        let disabled = SpyRegistration::new(false);
        assert_eq!(
            registration_state_for(true, &disabled).expect("disabled state"),
            StartupState::Disabled
        );
        assert_eq!(disabled.trace(), vec!["read"]);
    }

    #[test]
    fn startup_state_serializes_snake_case() {
        assert_eq!(
            serde_json::to_string(&StartupState::Enabled).expect("serialize enabled"),
            "\"enabled\""
        );
        assert_eq!(
            serde_json::to_string(&StartupState::Disabled).expect("serialize disabled"),
            "\"disabled\""
        );
        assert_eq!(
            serde_json::to_string(&StartupState::Unsupported).expect("serialize unsupported"),
            "\"unsupported\""
        );
    }

    #[test]
    fn debug_and_loose_builds_are_ineligible() {
        assert!(!is_supported_installation(true, true));
        assert!(!is_supported_installation(false, false));
        assert!(is_supported_installation(false, true));
    }

    #[test]
    fn executable_in_recorded_location_matches() {
        let dir = TempDir::new("match");
        let executable = dir.path().join("albada.exe");
        std::fs::write(&executable, b"").expect("seed executable");

        assert!(installation_matches(
            &executable,
            &[dir.path().to_path_buf()]
        ));
    }

    #[test]
    fn executable_in_subdirectory_does_not_match() {
        let dir = TempDir::new("subdir");
        let subdirectory = dir.path().join("bin");
        std::fs::create_dir(&subdirectory).expect("create subdirectory");
        let executable = subdirectory.join("albada.exe");
        std::fs::write(&executable, b"").expect("seed executable");

        assert!(!installation_matches(
            &executable,
            &[dir.path().to_path_buf()]
        ));
    }

    #[test]
    fn executable_in_different_location_does_not_match() {
        let executable_dir = TempDir::new("different-a");
        let other_dir = TempDir::new("different-b");
        let executable = executable_dir.path().join("albada.exe");
        std::fs::write(&executable, b"").expect("seed executable");

        assert!(!installation_matches(
            &executable,
            &[other_dir.path().to_path_buf()]
        ));
    }

    #[test]
    fn empty_recorded_location_does_not_match() {
        let dir = TempDir::new("empty-location");
        let executable = dir.path().join("albada.exe");
        std::fs::write(&executable, b"").expect("seed executable");

        assert!(!installation_matches(&executable, &[PathBuf::new()]));
        assert!(!installation_matches(&executable, &[]));
    }

    #[test]
    fn nsis_install_location_quotes_are_stripped() {
        assert_eq!(
            strip_surrounding_quotes("\"C:\\Program Files\\Albada\""),
            "C:\\Program Files\\Albada"
        );
        assert_eq!(strip_surrounding_quotes("C:\\Albada"), "C:\\Albada");
        assert_eq!(strip_surrounding_quotes("\"unbalanced"), "\"unbalanced");
    }

    #[test]
    fn quoted_location_is_normalized() {
        assert_eq!(
            normalize_recorded_location("  \"C:\\Users\\Bruno\\AppData\\Local\\Albada\"  "),
            Some(PathBuf::from("C:\\Users\\Bruno\\AppData\\Local\\Albada"))
        );
    }

    #[test]
    fn empty_install_dir_is_ignored() {
        assert_eq!(normalize_recorded_location(""), None);
        assert_eq!(normalize_recorded_location("   "), None);
        assert_eq!(normalize_recorded_location("\"\""), None);
    }

    #[test]
    fn unquoted_default_value_path_is_usable() {
        let dir = TempDir::new("default-value");
        let executable = dir.path().join("albada.exe");
        std::fs::write(&executable, b"").expect("seed executable");

        let raw = dir.path().to_string_lossy();
        let recorded = normalize_recorded_location(&raw).expect("default value normalizes");
        assert!(installation_matches(&executable, &[recorded]));
    }

    // --- Startup service transitions -------------------------------------
    //
    // These tests use cloneable fakes that share one operation trace so the
    // marker and adapter entries interleave in exact call order.

    type SharedTrace = Arc<Mutex<Vec<&'static str>>>;

    fn shared_trace() -> SharedTrace {
        Arc::new(Mutex::new(Vec::new()))
    }

    fn trace_vec(trace: &SharedTrace) -> Vec<&'static str> {
        trace.lock().unwrap().clone()
    }

    fn clear_trace(trace: &SharedTrace) {
        trace.lock().unwrap().clear();
    }

    fn test_failure() -> AppError {
        AppError::io("startup test failure")
    }

    /// Registration fake with one-shot failures and queued read overrides.
    ///
    /// `enable`/`disable` only mutate the fake state on success, matching the
    /// real adapter: a failed write must not look like a confirmed change. A
    /// queued read override returns the supplied value without changing the
    /// stored state, which is how a mismatched readback is simulated.
    #[derive(Clone)]
    struct FakeRegistration {
        state: Arc<Mutex<FakeRegistrationState>>,
        trace: SharedTrace,
    }

    struct FakeRegistrationState {
        enabled: bool,
        read_failures: usize,
        read_overrides: VecDeque<bool>,
        enable_failures: usize,
        disable_failures: usize,
    }

    impl FakeRegistration {
        fn new(enabled: bool, trace: SharedTrace) -> Self {
            Self {
                state: Arc::new(Mutex::new(FakeRegistrationState {
                    enabled,
                    read_failures: 0,
                    read_overrides: VecDeque::new(),
                    enable_failures: 0,
                    disable_failures: 0,
                })),
                trace,
            }
        }

        fn fail_next_read(&self) {
            self.state.lock().unwrap().read_failures += 1;
        }

        fn queue_reads(&self, values: &[bool]) {
            self.state
                .lock()
                .unwrap()
                .read_overrides
                .extend(values.iter().copied());
        }

        fn fail_next_enable(&self) {
            self.state.lock().unwrap().enable_failures += 1;
        }

        fn fail_next_disable(&self) {
            self.state.lock().unwrap().disable_failures += 1;
        }

        fn record(&self, operation: &'static str) {
            self.trace.lock().unwrap().push(operation);
        }
    }

    impl StartupRegistration for FakeRegistration {
        fn is_enabled(&self) -> Result<bool, AppError> {
            self.record("Read");
            let mut state = self.state.lock().unwrap();
            if state.read_failures > 0 {
                state.read_failures -= 1;
                return Err(test_failure());
            }
            if let Some(value) = state.read_overrides.pop_front() {
                return Ok(value);
            }
            Ok(state.enabled)
        }

        fn enable(&self) -> Result<(), AppError> {
            self.record("Enable");
            let mut state = self.state.lock().unwrap();
            if state.enable_failures > 0 {
                state.enable_failures -= 1;
                return Err(test_failure());
            }
            state.enabled = true;
            Ok(())
        }

        fn disable(&self) -> Result<(), AppError> {
            self.record("Disable");
            let mut state = self.state.lock().unwrap();
            if state.disable_failures > 0 {
                state.disable_failures -= 1;
                return Err(test_failure());
            }
            state.enabled = false;
            Ok(())
        }
    }

    /// Marker fake with one-shot read and write failures.
    #[derive(Clone)]
    struct FakeMarker {
        state: Arc<Mutex<FakeMarkerState>>,
        trace: SharedTrace,
    }

    struct FakeMarkerState {
        initialized: bool,
        read_failures: usize,
        write_failures: usize,
    }

    impl FakeMarker {
        fn new(initialized: bool, trace: SharedTrace) -> Self {
            Self {
                state: Arc::new(Mutex::new(FakeMarkerState {
                    initialized,
                    read_failures: 0,
                    write_failures: 0,
                })),
                trace,
            }
        }

        fn fail_next_read(&self) {
            self.state.lock().unwrap().read_failures += 1;
        }

        fn fail_next_write(&self) {
            self.state.lock().unwrap().write_failures += 1;
        }

        fn record(&self, operation: &'static str) {
            self.trace.lock().unwrap().push(operation);
        }
    }

    impl StartupMarker for FakeMarker {
        fn is_initialized(&self) -> Result<bool, AppError> {
            self.record("MarkerRead");
            let mut state = self.state.lock().unwrap();
            if state.read_failures > 0 {
                state.read_failures -= 1;
                return Err(test_failure());
            }
            Ok(state.initialized)
        }

        fn mark_initialized(&self) -> Result<(), AppError> {
            self.record("Mark");
            let mut state = self.state.lock().unwrap();
            if state.write_failures > 0 {
                state.write_failures -= 1;
                return Err(test_failure());
            }
            state.initialized = true;
            Ok(())
        }
    }

    fn count(trace: &[&'static str], operation: &str) -> usize {
        trace.iter().filter(|entry| **entry == operation).count()
    }

    #[test]
    fn startup_service_is_send_and_sync() {
        fn assert_send_and_sync<T: Send + Sync>() {}
        assert_send_and_sync::<StartupService>();
    }

    #[test]
    fn initialize_missing_marker_and_absent_entry_enables_once() {
        let trace = shared_trace();
        let registration = FakeRegistration::new(false, Arc::clone(&trace));
        let marker = FakeMarker::new(false, Arc::clone(&trace));
        let service = StartupService::new(true, registration, marker);

        assert_eq!(
            service.initialize_startup().expect("initialize"),
            StartupState::Enabled
        );
        assert_eq!(
            trace_vec(&trace),
            vec!["MarkerRead", "Read", "Enable", "Read", "Mark"]
        );
    }

    #[test]
    fn initialize_missing_marker_and_present_entry_adopts_without_enable() {
        let trace = shared_trace();
        let registration = FakeRegistration::new(true, Arc::clone(&trace));
        let marker = FakeMarker::new(false, Arc::clone(&trace));
        let service = StartupService::new(true, registration, marker);

        assert_eq!(
            service.initialize_startup().expect("initialize"),
            StartupState::Enabled
        );
        let recorded = trace_vec(&trace);
        assert_eq!(recorded, vec!["MarkerRead", "Read", "Mark"]);
        assert_eq!(count(&recorded, "Enable"), 0);
    }

    #[test]
    fn initialize_present_marker_and_absent_entry_reports_disabled() {
        let trace = shared_trace();
        let registration = FakeRegistration::new(false, Arc::clone(&trace));
        let marker = FakeMarker::new(true, Arc::clone(&trace));
        let service = StartupService::new(true, registration, marker);

        assert_eq!(
            service.initialize_startup().expect("initialize"),
            StartupState::Disabled
        );
        assert_eq!(trace_vec(&trace), vec!["MarkerRead", "Read"]);
    }

    #[test]
    fn initialize_present_marker_and_present_entry_reports_enabled() {
        let trace = shared_trace();
        let registration = FakeRegistration::new(true, Arc::clone(&trace));
        let marker = FakeMarker::new(true, Arc::clone(&trace));
        let service = StartupService::new(true, registration, marker);

        assert_eq!(
            service.initialize_startup().expect("initialize"),
            StartupState::Enabled
        );
        assert_eq!(trace_vec(&trace), vec!["MarkerRead", "Read"]);
    }

    #[test]
    fn explicit_off_marks_before_reading_and_skips_absent_disable() {
        let trace = shared_trace();
        let registration = FakeRegistration::new(false, Arc::clone(&trace));
        let marker = FakeMarker::new(false, Arc::clone(&trace));
        let service = StartupService::new(true, registration, marker);

        assert_eq!(
            service.set_startup_enabled(false).expect("disable"),
            StartupState::Disabled
        );
        let recorded = trace_vec(&trace);
        assert_eq!(recorded, vec!["MarkerRead", "Mark", "Read"]);
        assert_eq!(count(&recorded, "Disable"), 0);
    }

    #[test]
    fn explicit_off_marks_before_disabling_present_entry() {
        let trace = shared_trace();
        let registration = FakeRegistration::new(true, Arc::clone(&trace));
        let marker = FakeMarker::new(false, Arc::clone(&trace));
        let service = StartupService::new(true, registration, marker);

        assert_eq!(
            service.set_startup_enabled(false).expect("disable"),
            StartupState::Disabled
        );
        let recorded = trace_vec(&trace);
        assert_eq!(
            recorded,
            vec!["MarkerRead", "Mark", "Read", "Disable", "Read"]
        );
        let mark_position = recorded.iter().position(|entry| *entry == "Mark");
        let disable_position = recorded.iter().position(|entry| *entry == "Disable");
        assert!(
            mark_position.expect("mark recorded") < disable_position.expect("disable recorded"),
            "mark must precede disable"
        );
    }

    #[test]
    fn explicit_off_twice_disables_once() {
        let trace = shared_trace();
        let registration = FakeRegistration::new(true, Arc::clone(&trace));
        let marker = FakeMarker::new(true, Arc::clone(&trace));
        let service = StartupService::new(true, registration, marker);

        assert_eq!(
            service.set_startup_enabled(false).expect("first off"),
            StartupState::Disabled
        );
        let first = trace_vec(&trace);
        assert_eq!(first, vec!["MarkerRead", "Read", "Disable", "Read"]);
        assert_eq!(count(&first, "Disable"), 1);

        clear_trace(&trace);
        assert_eq!(
            service.set_startup_enabled(false).expect("second off"),
            StartupState::Disabled
        );
        assert_eq!(trace_vec(&trace), vec!["MarkerRead", "Read"]);
    }

    #[test]
    fn explicit_on_twice_enables_once() {
        let trace = shared_trace();
        let registration = FakeRegistration::new(false, Arc::clone(&trace));
        let marker = FakeMarker::new(true, Arc::clone(&trace));
        let service = StartupService::new(true, registration, marker);

        assert_eq!(
            service.set_startup_enabled(true).expect("first on"),
            StartupState::Enabled
        );
        let first = trace_vec(&trace);
        assert_eq!(first, vec!["MarkerRead", "Read", "Enable", "Read"]);
        assert_eq!(count(&first, "Enable"), 1);

        clear_trace(&trace);
        assert_eq!(
            service.set_startup_enabled(true).expect("second on"),
            StartupState::Enabled
        );
        assert_eq!(trace_vec(&trace), vec!["MarkerRead", "Read"]);
    }

    #[test]
    fn toggle_enable_error_propagates_without_readback() {
        let trace = shared_trace();
        let registration = FakeRegistration::new(false, Arc::clone(&trace));
        let marker = FakeMarker::new(true, Arc::clone(&trace));
        registration.fail_next_enable();
        let service = StartupService::new(true, registration, marker);

        let error = service.set_startup_enabled(true).expect_err("enable fails");
        assert_eq!(error.code, ErrorCode::Io);
        assert_eq!(trace_vec(&trace), vec!["MarkerRead", "Read", "Enable"]);
    }

    #[test]
    fn initialize_marker_read_error_is_safe_and_touches_no_adapter() {
        let trace = shared_trace();
        let registration = FakeRegistration::new(false, Arc::clone(&trace));
        let marker = FakeMarker::new(false, Arc::clone(&trace));
        marker.fail_next_read();
        let service = StartupService::new(true, registration, marker);

        let error = service.initialize_startup().expect_err("marker read fails");
        assert_eq!(error.code, ErrorCode::Io);
        let recorded = trace_vec(&trace);
        assert_eq!(recorded, vec!["MarkerRead"]);
        assert_eq!(count(&recorded, "Read"), 0);
        assert_eq!(count(&recorded, "Mark"), 0);
    }

    #[test]
    fn initialize_registration_read_error_is_not_treated_as_absent() {
        let trace = shared_trace();
        let registration = FakeRegistration::new(false, Arc::clone(&trace));
        let marker = FakeMarker::new(false, Arc::clone(&trace));
        registration.fail_next_read();
        let service = StartupService::new(true, registration, marker);

        let error = service
            .initialize_startup()
            .expect_err("registration read fails");
        assert_eq!(error.code, ErrorCode::Io);
        assert_eq!(trace_vec(&trace), vec!["MarkerRead", "Read"]);
    }

    #[test]
    fn toggle_readback_mismatch_errors_and_get_reports_os_state() {
        let trace = shared_trace();
        let registration = FakeRegistration::new(false, Arc::clone(&trace));
        let marker = FakeMarker::new(true, Arc::clone(&trace));
        // First read reports the current state; the readback after enable
        // reports the stale value, simulating a failed confirmation.
        registration.queue_reads(&[false, false]);
        let service = StartupService::new(true, registration, marker);

        let error = service
            .set_startup_enabled(true)
            .expect_err("readback mismatch");
        assert_eq!(error.code, ErrorCode::Io);
        let recorded = trace_vec(&trace);
        assert_eq!(recorded, vec!["MarkerRead", "Read", "Enable", "Read"]);
        assert_eq!(count(&recorded, "Enable"), 1);

        clear_trace(&trace);
        assert_eq!(
            service.get_startup_state().expect("fresh read"),
            StartupState::Enabled
        );
        assert_eq!(trace_vec(&trace), vec!["Read"]);
    }

    #[test]
    fn failed_default_readback_retries_without_second_enable() {
        let trace = shared_trace();
        let registration = FakeRegistration::new(false, Arc::clone(&trace));
        let marker = FakeMarker::new(false, Arc::clone(&trace));
        registration.queue_reads(&[false, false]);
        let service = StartupService::new(true, registration, marker);

        let error = service.initialize_startup().expect_err("readback mismatch");
        assert_eq!(error.code, ErrorCode::Io);
        let first = trace_vec(&trace);
        assert_eq!(first, vec!["MarkerRead", "Read", "Enable", "Read"]);
        assert_eq!(count(&first, "Mark"), 0);
        assert_eq!(count(&first, "Enable"), 1);

        clear_trace(&trace);
        assert_eq!(
            service.initialize_startup().expect("retry adopts"),
            StartupState::Enabled
        );
        let second = trace_vec(&trace);
        assert_eq!(second, vec!["MarkerRead", "Read", "Mark"]);
        assert_eq!(count(&second, "Enable"), 0);
    }

    #[test]
    fn failed_marker_write_after_enable_retries_without_second_enable() {
        let trace = shared_trace();
        let registration = FakeRegistration::new(false, Arc::clone(&trace));
        let marker = FakeMarker::new(false, Arc::clone(&trace));
        marker.fail_next_write();
        let service = StartupService::new(true, registration, marker);

        let error = service
            .initialize_startup()
            .expect_err("marker write fails");
        assert_eq!(error.code, ErrorCode::Io);
        let first = trace_vec(&trace);
        assert_eq!(first, vec!["MarkerRead", "Read", "Enable", "Read", "Mark"]);
        assert_eq!(count(&first, "Enable"), 1);

        clear_trace(&trace);
        assert_eq!(
            service.get_startup_state().expect("get"),
            StartupState::Enabled
        );
        assert_eq!(trace_vec(&trace), vec!["Read"]);

        clear_trace(&trace);
        assert_eq!(
            service.initialize_startup().expect("retry adopts"),
            StartupState::Enabled
        );
        let second = trace_vec(&trace);
        assert_eq!(second, vec!["MarkerRead", "Read", "Mark"]);
        assert_eq!(count(&second, "Enable"), 0);
        assert_eq!(count(&second, "Mark"), 1);
    }

    #[test]
    fn disable_error_then_initialize_only_reads() {
        let trace = shared_trace();
        let registration = FakeRegistration::new(true, Arc::clone(&trace));
        let marker = FakeMarker::new(true, Arc::clone(&trace));
        registration.fail_next_disable();
        let service = StartupService::new(true, registration, marker);

        let error = service
            .set_startup_enabled(false)
            .expect_err("disable fails");
        assert_eq!(error.code, ErrorCode::Io);

        clear_trace(&trace);
        assert_eq!(
            service.initialize_startup().expect("initialize"),
            StartupState::Enabled
        );
        let recorded = trace_vec(&trace);
        assert_eq!(recorded, vec!["MarkerRead", "Read"]);
        assert_eq!(count(&recorded, "Enable"), 0);
        assert_eq!(count(&recorded, "Disable"), 0);
        assert_eq!(count(&recorded, "Mark"), 0);
    }

    #[test]
    fn unwritable_marker_blocks_toggle_with_zero_adapter_writes() {
        let dir = TempDir::new("unwritable-service");
        let blocking_file = dir.path().join("blocking");
        std::fs::write(&blocking_file, b"x").expect("seed blocking file");
        let marker = InitializedMarker::new(blocking_file.join(STARTUP_MARKER_FILE));

        let trace = shared_trace();
        let registration = FakeRegistration::new(false, Arc::clone(&trace));
        let service = StartupService::new(true, registration, marker);

        let error = service
            .set_startup_enabled(true)
            .expect_err("marker unavailable");
        assert_eq!(error.code, ErrorCode::Io);
        assert!(trace_vec(&trace).is_empty(), "zero adapter writes");
    }

    #[test]
    fn repeated_get_reads_only_and_survives_failed_initialization() {
        let trace = shared_trace();
        let registration = FakeRegistration::new(false, Arc::clone(&trace));
        let marker = FakeMarker::new(false, Arc::clone(&trace));
        let service = StartupService::new(true, registration.clone(), marker);

        for _ in 0..3 {
            assert_eq!(
                service.get_startup_state().expect("get"),
                StartupState::Disabled
            );
        }
        assert_eq!(trace_vec(&trace), vec!["Read", "Read", "Read"]);

        clear_trace(&trace);
        registration.fail_next_read();
        assert!(service.initialize_startup().is_err());
        assert_eq!(trace_vec(&trace), vec!["MarkerRead", "Read"]);

        clear_trace(&trace);
        assert_eq!(
            service
                .get_startup_state()
                .expect("get after failed initialization"),
            StartupState::Disabled
        );
        assert_eq!(trace_vec(&trace), vec!["Read"]);
    }

    #[test]
    fn ineligible_service_returns_unsupported_without_operations() {
        let trace = shared_trace();
        let registration = FakeRegistration::new(false, Arc::clone(&trace));
        let marker = FakeMarker::new(false, Arc::clone(&trace));
        let service = StartupService::new(false, registration, marker);

        assert_eq!(
            service.initialize_startup().expect("initialize"),
            StartupState::Unsupported
        );
        assert_eq!(
            service.set_startup_enabled(true).expect("enable"),
            StartupState::Unsupported
        );
        assert_eq!(
            service.set_startup_enabled(false).expect("disable"),
            StartupState::Unsupported
        );
        assert_eq!(
            service.get_startup_state().expect("get"),
            StartupState::Unsupported
        );
        assert!(trace_vec(&trace).is_empty());
    }

    #[test]
    fn separate_markers_and_registrations_do_not_share_state() {
        // Each service gets its own disposable marker directory and adapter, so
        // a second profile with an explicit-Off marker initializes Disabled
        // while the first initializes Enabled. Real Windows profile isolation
        // (separate HKCU hives and app-local directories) remains a PH 1.7
        // runtime acceptance gate; this test only proves the services do not
        // share Rust state.
        let first_dir = TempDir::new("profile-first");
        let second_dir = TempDir::new("profile-second");

        let first_trace = shared_trace();
        let first_registration = FakeRegistration::new(false, Arc::clone(&first_trace));
        let first_service = StartupService::new(true, first_registration, marker_in(&first_dir));

        let second_trace = shared_trace();
        let second_registration = FakeRegistration::new(false, Arc::clone(&second_trace));
        let second_marker = marker_in(&second_dir);
        second_marker
            .mark_initialized()
            .expect("seed explicit-off marker");
        let second_service = StartupService::new(true, second_registration, second_marker);

        assert!(!marker_in(&first_dir)
            .is_initialized()
            .expect("first marker missing"));
        assert!(marker_in(&second_dir)
            .is_initialized()
            .expect("second marker present"));

        assert_eq!(
            first_service.initialize_startup().expect("first profile"),
            StartupState::Enabled
        );
        assert_eq!(
            second_service.initialize_startup().expect("second profile"),
            StartupState::Disabled
        );

        // The real markers are silent, so only the fake adapters record.
        let first_ops = trace_vec(&first_trace);
        assert_eq!(first_ops, vec!["Read", "Enable", "Read"]);
        let second_ops = trace_vec(&second_trace);
        assert_eq!(second_ops, vec!["Read"]);
        assert_eq!(count(&second_ops, "Enable"), 0);

        assert!(marker_in(&first_dir)
            .is_initialized()
            .expect("first marker created"));
        assert!(marker_in(&second_dir)
            .is_initialized()
            .expect("second marker preserved"));
    }
}
