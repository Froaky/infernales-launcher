//! Commands about the settings of the launcher.

use launcher_app::usecases::{GetSettings, UpdateSettings};
use tauri::State;

use crate::dto::SettingsDto;
use crate::error::UiError;
use crate::state::AppState;

// Tauri hands managed state over by value, so the lint cannot be satisfied here.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn get_settings(state: State<'_, AppState>) -> Result<SettingsDto, UiError> {
    Ok(GetSettings::new(&state.settings, &state.locale)
        .execute()
        .into())
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn update_settings(
    state: State<'_, AppState>,
    settings: SettingsDto,
) -> Result<SettingsDto, UiError> {
    let saved = UpdateSettings::new(&state.settings).execute(settings.into())?;
    Ok(saved.into())
}
