//! A [`VersionSource`] that also knows the profiles of a mod loader.

use launcher_domain::version::VersionId;
use launcher_domain::version::details::VersionDetails;

use crate::ports::{LoaderError, ModLoaderInstaller, VersionSource, VersionSourceError};

/// Answers the identifiers that are profiles of `loader` from the loader service, and every
/// other identifier from `versions`. Wrapping it once per loader keeps `ResolveVersion` and the
/// launch code unaware of which loaders exist.
pub struct LoaderProfiles<L, V> {
    loader: L,
    versions: V,
}

impl<L: ModLoaderInstaller, V: VersionSource> LoaderProfiles<L, V> {
    /// Profiles of `loader`, everything else from `versions`.
    #[must_use]
    pub fn new(loader: L, versions: V) -> Self {
        Self { loader, versions }
    }
}

impl<L, V> VersionSource for LoaderProfiles<L, V>
where
    L: ModLoaderInstaller + Sync,
    V: VersionSource + Sync,
{
    async fn fetch(&self, id: &VersionId) -> Result<VersionDetails, VersionSourceError> {
        let Some((build, game)) = self.loader.kind().parse_profile_id(id) else {
            return self.versions.fetch(id).await;
        };
        let details = self
            .loader
            .profile(&game, &build)
            .await
            .map_err(|error| profile_failure(error, id))?;
        if details.id == *id {
            Ok(details)
        } else {
            Err(VersionSourceError::InvalidData)
        }
    }
}

fn profile_failure(error: LoaderError, id: &VersionId) -> VersionSourceError {
    match error {
        LoaderError::Unsupported { .. } => VersionSourceError::NotFound { id: id.clone() },
        LoaderError::Unreachable => VersionSourceError::Unreachable,
        LoaderError::InvalidData => VersionSourceError::InvalidData,
        LoaderError::HostNotAllowed { host } => VersionSourceError::HostNotAllowed { host },
    }
}

#[cfg(test)]
#[path = "loader_profiles_tests.rs"]
mod tests;
