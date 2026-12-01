//! Port: where mods come from (Modrinth today).

use std::future::Future;
use std::time::Duration;

use launcher_domain::mods::search::{ModSearch, ModSearchPage};
use launcher_domain::mods::{ModProject, ModTarget, ModVersion, ModVersionId, ProjectId};

/// A catalogue of mods: search, details and versions.
///
/// Every call happens on demand, because the player asked for something: nothing polls and
/// nothing is fetched in the background. Whatever a source publishes is **untrusted data**:
/// the use cases never download from an address it gives without the verified downloader, and
/// never install a file whose hash and size it did not publish.
///
/// To add a source (`CurseForge`, for example), implement this trait and register its host
/// with a recorded decision. The contract in `testing::mod_source_contract` runs against
/// every implementation.
pub trait ModSource: Sync {
    /// The mods that match `search` and work with its target, one page of them.
    ///
    /// # Errors
    /// Returns a [`ModSourceError`] when the source cannot answer.
    fn search(
        &self,
        search: &ModSearch,
    ) -> impl Future<Output = Result<ModSearchPage, ModSourceError>> + Send;

    /// One project, by id or slug.
    ///
    /// # Errors
    /// Returns [`ModSourceError::NotFound`] when there is no such project, or another
    /// [`ModSourceError`] when the source cannot answer.
    fn project(
        &self,
        id: &ProjectId,
    ) -> impl Future<Output = Result<ModProject, ModSourceError>> + Send;

    /// Several projects, by id or slug, in one request. Those that do not exist are left out.
    ///
    /// # Errors
    /// Returns a [`ModSourceError`] when the source cannot answer.
    fn projects(
        &self,
        ids: &[ProjectId],
    ) -> impl Future<Output = Result<Vec<ModProject>, ModSourceError>> + Send;

    /// The versions of a project that work with `target`, in no particular order. Empty when
    /// the project has none.
    ///
    /// # Errors
    /// Returns [`ModSourceError::NotFound`] when there is no such project, or another
    /// [`ModSourceError`] when the source cannot answer.
    fn project_versions(
        &self,
        project: &ProjectId,
        target: &ModTarget,
    ) -> impl Future<Output = Result<Vec<ModVersion>, ModSourceError>> + Send;

    /// Specific versions, in one request. Those that do not exist are left out.
    ///
    /// # Errors
    /// Returns a [`ModSourceError`] when the source cannot answer.
    fn versions(
        &self,
        ids: &[ModVersionId],
    ) -> impl Future<Output = Result<Vec<ModVersion>, ModSourceError>> + Send;
}

impl<S: ModSource + ?Sized> ModSource for &S {
    fn search(
        &self,
        search: &ModSearch,
    ) -> impl Future<Output = Result<ModSearchPage, ModSourceError>> + Send {
        (**self).search(search)
    }

    fn project(
        &self,
        id: &ProjectId,
    ) -> impl Future<Output = Result<ModProject, ModSourceError>> + Send {
        (**self).project(id)
    }

    fn projects(
        &self,
        ids: &[ProjectId],
    ) -> impl Future<Output = Result<Vec<ModProject>, ModSourceError>> + Send {
        (**self).projects(ids)
    }

    fn project_versions(
        &self,
        project: &ProjectId,
        target: &ModTarget,
    ) -> impl Future<Output = Result<Vec<ModVersion>, ModSourceError>> + Send {
        (**self).project_versions(project, target)
    }

    fn versions(
        &self,
        ids: &[ModVersionId],
    ) -> impl Future<Output = Result<Vec<ModVersion>, ModSourceError>> + Send {
        (**self).versions(ids)
    }
}

/// Why a mod source could not answer.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ModSourceError {
    /// The project does not exist.
    #[error("the project does not exist")]
    NotFound,
    /// The source could not be reached (offline, timeout, server error).
    #[error("the mod source could not be reached")]
    Unreachable,
    /// The source asked to slow down and the wait it asked for is longer than the launcher
    /// is willing to wait.
    #[error("the mod source is busy; try again in a moment")]
    RateLimited {
        /// How long the source asked to wait, if it said so.
        retry_after: Option<Duration>,
    },
    /// The source answered with data that could not be understood.
    #[error("the mod source returned data that could not be understood")]
    InvalidData,
    /// The source lives on a host that is not on the allowed list.
    #[error("the host {host} is not on the allowed list")]
    HostNotAllowed {
        /// The refused host.
        host: String,
    },
}
