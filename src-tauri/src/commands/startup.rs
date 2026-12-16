use crate::error::AppError;
use crate::startup::{StartupService, StartupState};
use tauri::State;

/// Read the confirmed current-user Windows startup registration.
#[tauri::command]
pub fn get_startup_state(startup: State<'_, StartupService>) -> Result<StartupState, AppError> {
    startup.get_startup_state()
}

/// Apply an explicit current-user Windows startup preference and read it back.
#[tauri::command]
pub fn set_startup_enabled(
    startup: State<'_, StartupService>,
    enabled: bool,
) -> Result<StartupState, AppError> {
    startup.set_startup_enabled(enabled)
}
