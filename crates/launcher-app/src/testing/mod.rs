//! In-memory fakes of the ports, for tests.
//!
//! Only compiled for this crate's own tests or when the `testing` feature is enabled, so they
//! never reach a release build.

mod version_catalog;
mod version_source;

pub use version_catalog::InMemoryVersionCatalog;
pub use version_source::InMemoryVersionSource;
