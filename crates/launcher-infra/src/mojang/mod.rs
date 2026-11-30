//! Adapters for the official Mojang services.

mod asset_index;
mod catalog;
mod manifest;
mod source;
mod version_json;

/// Largest metadata document (manifest, version file, asset index) read into memory.
/// The biggest real ones are well under 1 MiB.
const METADATA_LIMIT: usize = 8 * 1024 * 1024;

pub use asset_index::{MojangAssetIndexSource, parse_asset_index};
pub use catalog::MojangVersionCatalog;
pub use source::MojangVersionSource;
pub use version_json::{VersionJsonError, parse_version_json};
