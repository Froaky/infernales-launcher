//! Fake [`VersionSource`] that answers from memory.

use std::collections::HashMap;

use launcher_domain::version::VersionId;
use launcher_domain::version::details::VersionDetails;

use crate::ports::{VersionSource, VersionSourceError};

/// A [`VersionSource`] with fixed files, keyed by their identifier.
#[derive(Debug, Clone, Default)]
pub struct InMemoryVersionSource {
    versions: HashMap<VersionId, VersionDetails>,
    failure: Option<VersionSourceError>,
}

impl InMemoryVersionSource {
    /// A source that knows exactly `versions`; any other id is [`VersionSourceError::NotFound`].
    #[must_use]
    pub fn with_versions(versions: impl IntoIterator<Item = VersionDetails>) -> Self {
        Self {
            versions: versions
                .into_iter()
                .map(|details| (details.id.clone(), details))
                .collect(),
            failure: None,
        }
    }

    /// A source that always fails with `error`.
    #[must_use]
    pub fn failing(error: VersionSourceError) -> Self {
        Self {
            versions: HashMap::new(),
            failure: Some(error),
        }
    }

    fn answer(&self, id: &VersionId) -> Result<VersionDetails, VersionSourceError> {
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        self.versions
            .get(id)
            .cloned()
            .ok_or_else(|| VersionSourceError::NotFound { id: id.clone() })
    }
}

impl VersionSource for InMemoryVersionSource {
    fn fetch(
        &self,
        id: &VersionId,
    ) -> impl Future<Output = Result<VersionDetails, VersionSourceError>> + Send {
        std::future::ready(self.answer(id))
    }
}
