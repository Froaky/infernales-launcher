//! Desktop shell of Infernales.
//!
//! This is a composition root: it builds the real adapters, injects them into the use cases and
//! exposes thin commands to the UI. It contains no business rules. See `docs/ARQUITECTURA.md`.

// Hides the console window in release builds on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod dto;
mod error;
mod events;
mod game_window;
mod operations;
mod state;

use std::process::ExitCode;

use commands::VersionLister;
use launcher_domain::network::AllowedHosts;
use launcher_infra::http::default_client;
use launcher_infra::mojang::MojangVersionCatalog;
use state::AppState;
use tauri::{AppHandle, Manager, RunEvent, WindowEvent};

// The list of commands is read row by row: splitting it would only hide which ones exist.
#[allow(clippy::too_many_lines)]
fn main() -> ExitCode {
    let built = tauri::Builder::default()
        .setup(|app| {
            let client = default_client()?;
            let catalog = MojangVersionCatalog::new(client, AllowedHosts::official());
            app.manage(VersionLister::new(catalog));
            app.manage(AppState::new(&state::data_folder()?)?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_versions,
            commands::instances::instance_limits,
            commands::instances::list_instances,
            commands::instances::list_loaders,
            commands::instances::create_instance,
            commands::instances::delete_instance,
            commands::instance_changes::update_instance_settings,
            commands::instance_changes::rename_instance,
            commands::instance_changes::duplicate_instance,
            commands::instance_changes::open_instance_folder,
            commands::settings::get_settings,
            commands::settings::update_settings,
            commands::account::get_account,
            commands::account::set_account,
            commands::operations::install_instance,
            commands::operations::repair_instance,
            commands::operations::play_instance,
            commands::operations::cancel_operation,
            commands::operations::stop_game,
            commands::operations::get_game_log,
            commands::mods::search_mods,
            commands::mods::get_mod,
            commands::mods::get_mod_icon,
            commands::mods::list_recipes,
            commands::mods::plan_mod_install,
            commands::mods::plan_mod_updates,
            commands::mods::install_mods,
            commands::mods::update_mods,
            commands::mods::list_instance_mods,
            commands::mods::plan_mod_removal,
            commands::mods::remove_mods,
            commands::tuning::detect_hardware,
            commands::tuning::correct_hardware,
            commands::tuning::recommend_tuning,
            commands::tuning::apply_tuning,
            commands::tuning::undo_tuning,
        ])
        .build(tauri::generate_context!());

    match built {
        Ok(app) => {
            app.run(on_event);
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Closing the window cancels the operations in progress. While a game runs, the process
/// stays without a window (the `WebView2` is freed) and ends with the last game; see
/// `operations::run_play`.
fn on_event(app: &AppHandle, event: RunEvent) {
    match event {
        RunEvent::WindowEvent {
            event: WindowEvent::Destroyed,
            ..
        } => {
            if let Some(state) = app.try_state::<AppState>() {
                state.activity.cancel_all_operations();
            }
        }
        RunEvent::ExitRequested {
            code: None, api, ..
        } => {
            let has_games = app
                .try_state::<AppState>()
                .is_some_and(|state| state.activity.has_running_games());
            if has_games {
                api.prevent_exit();
            }
        }
        _ => {}
    }
}
