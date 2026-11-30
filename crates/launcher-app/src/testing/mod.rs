//! In-memory fakes of the ports, for tests.
//!
//! Only compiled for this crate's own tests or when the `testing` feature is enabled, so they
//! never reach a release build.

mod version_catalog;

pub use version_catalog::InMemoryVersionCatalog;
