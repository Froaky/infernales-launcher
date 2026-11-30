//! Ports: what the use cases need from the outside world.

mod clock;
mod downloader;
mod installed_files;
mod progress_sink;
mod sha1_hasher;
mod version_catalog;
mod version_source;

pub use clock::Clock;
pub use downloader::{DownloadError, Downloader};
pub use installed_files::{InstalledFiles, StorageError};
pub use progress_sink::{ProgressEvent, ProgressSink};
pub use sha1_hasher::Sha1Hasher;
pub use version_catalog::{CatalogError, VersionCatalog};
pub use version_source::{VersionSource, VersionSourceError};
