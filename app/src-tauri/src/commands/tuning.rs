//! Commands of "My PC": detect the computer, correct the detection, recommend a configuration
//! for an instance, apply the ticked rows and undo.
//!
//! Thin on purpose. They only run when the player asks (nothing at startup) and none of them
//! touches the network. Reading the computer starts programs of the operating system and the
//! rest reads and writes files, so each one runs on a thread meant for blocking work.

use launcher_app::usecases::{ApplyTuning, CorrectHardware, RecommendTuning, UndoTuning};
use launcher_domain::instance::InstanceId;
use launcher_domain::tuning::Setting;
use launcher_infra::time::SystemWallClock;
use tauri::{AppHandle, Manager};

use crate::dto::{
    HardwareDto, HardwareReportDto, SettingDto, TuningAppliedDto, TuningBackupDto, TuningReportDto,
};
use crate::error::UiError;
use crate::state::AppState;

/// Runs `work` on a blocking thread with the state of the app.
async fn blocking<T, F>(app: AppHandle, work: F) -> Result<T, UiError>
where
    T: Send + 'static,
    F: FnOnce(&AppState) -> Result<T, UiError> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(move || work(&app.state::<AppState>()))
        .await
        .map_err(|_| UiError::plain("app.unknown_error"))?
}

/// The computer as the launcher sees it: what was detected, what the player corrected and the
/// result, which is what the rules use. Read from the system the first time and kept.
#[tauri::command(rename_all = "snake_case")]
pub async fn detect_hardware(app: AppHandle) -> Result<HardwareReportDto, UiError> {
    blocking(app, |state| {
        Ok(HardwareReportDto::from(&state.detect_hardware().execute()))
    })
    .await
}

/// Saves what the player corrected by hand and returns the new report. The parts that are set
/// replace the detected ones; this replaces the previous corrections as a whole, so send the
/// ones to keep again, and an all-empty `HardwareDto` clears them.
#[tauri::command(rename_all = "snake_case")]
pub async fn correct_hardware(
    app: AppHandle,
    correction: HardwareDto,
) -> Result<HardwareReportDto, UiError> {
    blocking(app, move |state| {
        CorrectHardware::new(&state.hardware_corrections).execute(correction.into())?;
        Ok(HardwareReportDto::from(&state.detect_hardware().execute()))
    })
    .await
}

/// The class of the computer and the recommended configuration of one instance, with the
/// current value of every row. Changes nothing.
#[tauri::command(rename_all = "snake_case")]
pub async fn recommend_tuning(
    app: AppHandle,
    instance_id: String,
) -> Result<TuningReportDto, UiError> {
    let id = InstanceId::parse(&instance_id)?;
    blocking(app, move |state| {
        let report = RecommendTuning::new(state.tuning_ports())
            .execute(&id)
            .map_err(|error| UiError::from(error).and("instance_id", id.to_string()))?;
        Ok(TuningReportDto::from(&report))
    })
    .await
}

/// Applies the ticked rows to one instance, after a dated copy of its `options.txt` and
/// `instance.json`. The interface sends only which rows it ticked; the values are computed
/// again here. Ticking the mods row installs nothing: the answer carries the recipe to offer
/// with `plan_mod_install` and `install_mods`.
#[tauri::command(rename_all = "snake_case")]
pub async fn apply_tuning(
    app: AppHandle,
    instance_id: String,
    settings: Vec<SettingDto>,
) -> Result<TuningAppliedDto, UiError> {
    let id = InstanceId::parse(&instance_id)?;
    let chosen: Vec<Setting> = settings.into_iter().map(Setting::from).collect();
    blocking(app, move |state| {
        let apply = ApplyTuning::new(
            state.tuning_ports(),
            SystemWallClock,
            state.activity.clone(),
        );
        let applied = apply
            .execute(&id, &chosen)
            .map_err(|error| UiError::from(error).and("instance_id", id.to_string()))?;
        Ok(TuningAppliedDto::from(&applied))
    })
    .await
}

/// Puts back the `options.txt` and `instance.json` as they were before the last change of this
/// instance; each call goes back one change. `tuning.nothing_to_undo` when there is none.
#[tauri::command(rename_all = "snake_case")]
pub async fn undo_tuning(app: AppHandle, instance_id: String) -> Result<TuningBackupDto, UiError> {
    let id = InstanceId::parse(&instance_id)?;
    blocking(app, move |state| {
        let backup = UndoTuning::new(&state.tuning_backups, state.activity.clone())
            .execute(&id)
            .map_err(|error| UiError::from(error).and("instance_id", id.to_string()))?;
        Ok(TuningBackupDto::from(backup))
    })
    .await
}
