//! Use cases: look for mods and read the details of one, for an instance.

use launcher_domain::instance::InstanceId;
use launcher_domain::mods::search::{ModSearch, ModSearchPage, SortOrder};
use launcher_domain::mods::{
    InstalledMod, ModProject, ModTarget, ModVersion, ProjectId, select_version,
};

use super::ModsError;
use super::icons::IconAddresses;
use super::plan::target_of;
use crate::ports::{InstanceModsStore, InstanceRepository, ModSource, ModSourceError};

/// A page of results and which of them the instance already has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModSearchResults {
    /// The page.
    pub page: ModSearchPage,
    /// The projects of the page that Infernales installed in the instance.
    pub installed: Vec<ProjectId>,
}

/// Searches the mod source for mods that work with an instance.
///
/// The text the player typed is the only thing sent: a search is made when they ask for it,
/// never in the background.
pub struct SearchMods<R, S, M> {
    instances: R,
    source: S,
    store: M,
    icons: IconAddresses,
}

impl<R: InstanceRepository, S: ModSource, M: InstanceModsStore> SearchMods<R, S, M> {
    /// The use case over the given ports. Icon addresses of the results are remembered in
    /// `icons`.
    #[must_use]
    pub fn new(instances: R, source: S, store: M, icons: IconAddresses) -> Self {
        Self {
            instances,
            source,
            store,
            icons,
        }
    }

    /// One page of the mods that match `text` and work with the Minecraft version and loader
    /// of the instance `id`.
    ///
    /// # Errors
    /// Returns [`ModsError::NoLoader`] for an instance without a mod loader, the reason the
    /// instance or its list of mods cannot be read, or the failure of the mod source.
    pub async fn execute(
        &self,
        id: &InstanceId,
        search: SearchQuery<'_>,
    ) -> Result<ModSearchResults, ModsError> {
        let instance = self.instances.get(id)?;
        let target = target_of(&instance)?;
        let query =
            ModSearch::new(search.text, target, search.order).page(search.offset, search.limit);
        let page = self.source.search(&query).await?;
        for hit in &page.hits {
            self.icons.remember(hit);
        }
        let installed = self.store.load(id)?;
        let installed = page
            .hits
            .iter()
            .filter(|hit| installed.get(&hit.id).is_some())
            .map(|hit| hit.id.clone())
            .collect();
        Ok(ModSearchResults { page, installed })
    }
}

/// What the player typed and how they want the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchQuery<'a> {
    /// Words to look for; may be empty.
    pub text: &'a str,
    /// The order of the results.
    pub order: SortOrder,
    /// How many results to skip.
    pub offset: u32,
    /// How many results to return.
    pub limit: u32,
}

/// A project, and what installing it in an instance would be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModDetail {
    /// The project.
    pub project: ModProject,
    /// The version that would be installed in the instance, or `None` when the project has
    /// nothing for its Minecraft version and loader.
    pub version: Option<ModVersion>,
    /// What Infernales installed of it in the instance, if anything.
    pub installed: Option<InstalledMod>,
}

/// Reads one project and the version that would be installed.
pub struct GetMod<R, S, M> {
    instances: R,
    source: S,
    store: M,
    icons: IconAddresses,
}

impl<R: InstanceRepository, S: ModSource, M: InstanceModsStore> GetMod<R, S, M> {
    /// The use case over the given ports.
    #[must_use]
    pub fn new(instances: R, source: S, store: M, icons: IconAddresses) -> Self {
        Self {
            instances,
            source,
            store,
            icons,
        }
    }

    /// The details of `project` for the instance `id`.
    ///
    /// # Errors
    /// Returns [`ModsError::UnknownProject`] when the source has no such project,
    /// [`ModsError::NoLoader`] for an instance without a mod loader, or the reason the
    /// instance cannot be read or the source cannot answer.
    pub async fn execute(
        &self,
        id: &InstanceId,
        project: &ProjectId,
    ) -> Result<ModDetail, ModsError> {
        let instance = self.instances.get(id)?;
        let target = target_of(&instance)?;
        let found = self
            .source
            .project(project)
            .await
            .map_err(|error| match error {
                ModSourceError::NotFound => ModsError::UnknownProject(project.clone()),
                other => ModsError::Source(other),
            })?;
        self.icons.remember(&found);
        let versions = self.source.project_versions(&found.id, &target).await?;
        let installed = self.store.load(id)?.get(&found.id).cloned();
        Ok(ModDetail {
            version: best_of(&versions, &target),
            project: found,
            installed,
        })
    }
}

fn best_of(versions: &[ModVersion], target: &ModTarget) -> Option<ModVersion> {
    select_version(versions, target).cloned()
}
