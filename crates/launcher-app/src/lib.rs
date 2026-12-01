//! Use cases and ports of Infernales.
//!
//! A *use case* orchestrates the business rules of `launcher-domain` to fulfil one user goal.
//! A *port* is a trait that describes something a use case needs from the outside world
//! (network, disk, processes) without saying how it is done. Adapters in `launcher-infra`
//! implement the ports. See `docs/ARQUITECTURA.md`.

#![deny(missing_docs)]

pub mod accounts;
pub mod activity;
pub mod cancellation;
mod concurrency;
pub mod game_log;
pub mod game_log_file;
pub mod loader_profiles;
pub mod ports;
pub mod progress;
pub mod retry;
pub mod usecases;

#[cfg(any(test, feature = "testing"))]
pub mod testing;
