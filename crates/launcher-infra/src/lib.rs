//! Adapters that implement the ports defined in `launcher-app`.
//!
//! This is the only layer that talks to the network, the disk or the operating system.
//! It must not contain business rules. See `docs/ARQUITECTURA.md`.

#![deny(missing_docs)]

pub mod account_store;
pub mod app_paths;
pub mod download;
pub mod files;
pub mod folder_opener;
pub mod game_folder_copier;
pub mod game_logs;
pub mod game_options;
pub mod hardware_probe;
pub mod hardware_store;
pub mod hash;
pub mod http;
pub mod instance_store;
pub mod loaders;
pub mod mod_files;
pub mod mod_icons;
pub mod modrinth;
pub mod mods_store;
pub mod mojang;
pub mod natives;
mod natives_manifest;
pub mod process;
pub mod recipes;
pub mod settings_store;
pub mod system_locale;
pub mod system_memory;
pub mod time;
pub mod transport;
pub mod tuning_backups;
mod versioned_json;

#[cfg(test)]
mod testing;
