//! Adapters that implement the ports defined in `launcher-app`.
//!
//! This is the only layer that talks to the network, the disk or the operating system.
//! It must not contain business rules. See `docs/ARQUITECTURA.md`.

#![deny(missing_docs)]

pub mod account_store;
pub mod app_paths;
pub mod download;
pub mod files;
pub mod hash;
pub mod http;
pub mod instance_store;
pub mod mojang;
pub mod natives;
pub mod process;
pub mod time;
pub mod transport;
mod versioned_json;

#[cfg(test)]
mod testing;
