//! Ports: what the use cases need from the outside world.

mod sha1_hasher;
mod version_catalog;
mod version_source;

pub use sha1_hasher::Sha1Hasher;
pub use version_catalog::{CatalogError, VersionCatalog};
pub use version_source::{VersionSource, VersionSourceError};
