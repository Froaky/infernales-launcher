//! Pure business rules of Infernales.
//!
//! This crate is the innermost layer: it must not perform I/O, use `async`, read the clock
//! or depend on any infrastructure crate. See `docs/ARQUITECTURA.md`.

#![deny(missing_docs)]

pub mod account;
pub mod game_log_file;
pub mod game_output;
pub mod hardware;
pub mod install;
pub mod instance;
pub mod integrity;
pub mod java_runtime;
pub mod launch;
pub mod loader;
pub mod log_redaction;
pub mod mods;
pub mod network;
pub mod relative_path;
pub mod settings;
pub mod tuning;
pub mod version;
