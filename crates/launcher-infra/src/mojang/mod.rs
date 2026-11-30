//! Adapters for the official Mojang services.

mod catalog;
mod manifest;
mod version_json;

pub use catalog::MojangVersionCatalog;
pub use version_json::{VersionJsonError, parse_version_json};
