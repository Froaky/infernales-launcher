//! Use case: list the Minecraft versions a player can install.

use launcher_domain::version::{VersionKind, VersionSummary};

use crate::ports::{CatalogError, VersionCatalog};

/// Lists the available versions, filtered by release channel.
pub struct ListVersions<C> {
    catalog: C,
}

impl<C: VersionCatalog> ListVersions<C> {
    /// Creates the use case on top of a version catalog.
    #[must_use]
    pub fn new(catalog: C) -> Self {
        Self { catalog }
    }

    /// Returns the versions whose kind is in `kinds`, in the catalog's order (newest first).
    ///
    /// # Errors
    /// Propagates the [`CatalogError`] of the catalog.
    pub async fn execute(
        &self,
        kinds: &[VersionKind],
    ) -> Result<Vec<VersionSummary>, CatalogError> {
        let all = self.catalog.fetch().await?;
        Ok(all
            .into_iter()
            .filter(|version| kinds.contains(&version.kind))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use launcher_domain::version::VersionId;

    use super::*;
    use crate::testing::InMemoryVersionCatalog;

    fn summary(id: &str, kind: VersionKind) -> VersionSummary {
        VersionSummary {
            id: VersionId::parse(id).unwrap(),
            kind,
        }
    }

    fn sample_catalog() -> InMemoryVersionCatalog {
        InMemoryVersionCatalog::with_versions(vec![
            summary("24w10a", VersionKind::Snapshot),
            summary("1.21.4", VersionKind::Release),
            summary("1.20.4", VersionKind::Release),
            summary("b1.7.3", VersionKind::OldBeta),
        ])
    }

    #[tokio::test]
    async fn returns_only_the_requested_kinds_keeping_the_catalog_order() {
        let use_case = ListVersions::new(sample_catalog());

        let versions = use_case.execute(&[VersionKind::Release]).await.unwrap();

        let ids: Vec<&str> = versions.iter().map(|version| version.id.as_str()).collect();
        assert_eq!(ids, ["1.21.4", "1.20.4"]);
    }

    #[tokio::test]
    async fn returns_several_kinds_when_asked() {
        let use_case = ListVersions::new(sample_catalog());

        let versions = use_case
            .execute(&[VersionKind::Snapshot, VersionKind::OldBeta])
            .await
            .unwrap();

        assert_eq!(versions.len(), 2);
    }

    #[tokio::test]
    async fn returns_nothing_when_no_kind_is_requested() {
        let use_case = ListVersions::new(sample_catalog());

        assert_eq!(use_case.execute(&[]).await.unwrap(), Vec::new());
    }

    #[tokio::test]
    async fn propagates_catalog_failures() {
        let use_case =
            ListVersions::new(InMemoryVersionCatalog::failing(CatalogError::Unreachable));

        let result = use_case.execute(&[VersionKind::Release]).await;

        assert_eq!(result, Err(CatalogError::Unreachable));
    }
}
