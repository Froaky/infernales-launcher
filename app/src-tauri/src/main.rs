//! Desktop shell of Infernales.
//!
//! This is a composition root: it builds the real adapters, injects them into the use cases and
//! exposes thin commands to the UI. It contains no business rules. See `docs/ARQUITECTURA.md`.

// Hides the console window in release builds on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod dto;
mod error;

use std::process::ExitCode;

use commands::VersionLister;
use launcher_domain::network::AllowedHosts;
use launcher_infra::http::default_client;
use launcher_infra::mojang::MojangVersionCatalog;
use tauri::Manager;

fn main() -> ExitCode {
    let result = tauri::Builder::default()
        .setup(|app| {
            let client = default_client()?;
            let catalog = MojangVersionCatalog::new(client, AllowedHosts::official());
            app.manage(VersionLister::new(catalog));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![commands::list_versions])
        .run(tauri::generate_context!());

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
