//! Fake [`VersionCatalog`] that answers from memory.

use launcher_domain::version::VersionSummary;

use crate::ports::{CatalogError, VersionCatalog};

/// A [`VersionCatalog`] with a fixed answer.
#[derive(Debug, Clone)]
pub struct InMemoryVersionCatalog {
    answer: Result<Vec<VersionSummary>, CatalogError>,
}

impl InMemoryVersionCatalog {
    /// A catalog that always returns `versions`.
    #[must_use]
    pub fn with_versions(versions: Vec<VersionSummary>) -> Self {
        Self {
            answer: Ok(versions),
        }
    }

    /// A catalog that always fails with `error`.
    #[must_use]
    pub fn failing(error: CatalogError) -> Self {
        Self { answer: Err(error) }
    }
}

impl VersionCatalog for InMemoryVersionCatalog {
    fn fetch(&self) -> impl Future<Output = Result<Vec<VersionSummary>, CatalogError>> + Send {
        std::future::ready(self.answer.clone())
    }
}
