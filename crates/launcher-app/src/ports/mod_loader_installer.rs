//! Port: where the profile of a mod loader comes from.

use std::future::Future;

use launcher_domain::loader::{LoaderBuild, LoaderKind, LoaderVersion};
use launcher_domain::version::VersionId;
use launcher_domain::version::details::VersionDetails;

/// The metadata service of one mod loader (Fabric's, for example).
///
/// Installing a loader is not running an installer program: the service publishes a *profile*,
/// a version file that inherits from the Minecraft version and adds the loader's libraries
/// and main class. The files are then installed like any other version, so they go through
/// the same verified downloader, with the same cancellation and progress.
///
/// Every call happens on demand: nothing polls and nothing is cached in the background. To
/// support a new loader, implement this trait and add its [`LoaderKind`] to the domain.
pub trait ModLoaderInstaller {
    /// Which loader this is. Never [`LoaderKind::Vanilla`].
    fn kind(&self) -> LoaderKind;

    /// The builds of the loader that work with `game`, **newest first**. Empty when the loader
    /// does not support that Minecraft version.
    ///
    /// # Errors
    /// Returns a [`LoaderError`] when the service cannot be reached or answers nonsense.
    fn builds(
        &self,
        game: &VersionId,
    ) -> impl Future<Output = Result<Vec<LoaderBuild>, LoaderError>> + Send;

    /// The profile of `build` over `game`. Its identifier is
    /// [`LoaderKind::profile_id`] and it inherits from `game`.
    ///
    /// # Errors
    /// Returns [`LoaderError::Unsupported`] when the loader has no such build for `game`, or
    /// another [`LoaderError`] when the service fails or its answer is not that profile.
    fn profile(
        &self,
        game: &VersionId,
        build: &LoaderVersion,
    ) -> impl Future<Output = Result<VersionDetails, LoaderError>> + Send;

    /// Every Minecraft version the loader supports, as the service lists them.
    ///
    /// # Errors
    /// Returns a [`LoaderError`] when the service cannot be reached or answers nonsense.
    fn game_versions(&self) -> impl Future<Output = Result<Vec<VersionId>, LoaderError>> + Send;
}

impl<L: ModLoaderInstaller + ?Sized> ModLoaderInstaller for &L {
    fn kind(&self) -> LoaderKind {
        (**self).kind()
    }

    fn builds(
        &self,
        game: &VersionId,
    ) -> impl Future<Output = Result<Vec<LoaderBuild>, LoaderError>> + Send {
        (**self).builds(game)
    }

    fn profile(
        &self,
        game: &VersionId,
        build: &LoaderVersion,
    ) -> impl Future<Output = Result<VersionDetails, LoaderError>> + Send {
        (**self).profile(game, build)
    }

    fn game_versions(&self) -> impl Future<Output = Result<Vec<VersionId>, LoaderError>> + Send {
        (**self).game_versions()
    }
}

/// Why a loader service could not answer.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LoaderError {
    /// The loader has no such build for the Minecraft version.
    #[error("the loader has no build {build} for Minecraft {game}")]
    Unsupported {
        /// The Minecraft version.
        game: VersionId,
        /// The requested build.
        build: LoaderVersion,
    },
    /// The service could not be reached (offline, timeout, server error).
    #[error("the loader service could not be reached")]
    Unreachable,
    /// The service answered with data that could not be understood, or with a profile other
    /// than the one asked for.
    #[error("the loader service returned data that could not be understood")]
    InvalidData,
    /// The service lives on a host that is not on the allowed list.
    #[error("the host {host} is not on the allowed list")]
    HostNotAllowed {
        /// The refused host.
        host: String,
    },
}
