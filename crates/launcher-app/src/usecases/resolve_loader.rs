//! Use case: turn what the player wants ("with mods", "Fabric") into the loader and build an
//! instance will be created with.

use launcher_domain::instance::Loader;
use launcher_domain::loader::{
    ChooseLoaderError, LoaderKind, LoaderVersion, LoaderWish, choose_loader, latest_stable_build,
};
use launcher_domain::version::VersionId;

use crate::ports::{LoaderError, ModLoaderInstaller};

/// A loader that supports a Minecraft version, with the build it would be installed with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoaderOption {
    /// Which loader.
    pub kind: LoaderKind,
    /// Its newest stable build for the version.
    pub recommended: LoaderVersion,
}

/// Chooses the loader of a new instance and the build to install, asking the loader service
/// only when the player wants mods.
pub struct ResolveLoader<L> {
    loader: L,
}

impl<L: ModLoaderInstaller> ResolveLoader<L> {
    /// The use case over the service of `loader`.
    #[must_use]
    pub fn new(loader: L) -> Self {
        Self { loader }
    }

    /// The mod loaders that support `game`, each with its newest stable build; empty when none
    /// does (so the interface can say so before the player creates anything).
    ///
    /// # Errors
    /// Returns [`ResolveLoaderError::Service`] when the service fails.
    pub async fn options(&self, game: &VersionId) -> Result<Vec<LoaderOption>, ResolveLoaderError> {
        let builds = self.loader.builds(game).await?;
        Ok(latest_stable_build(&builds)
            .map(|build| LoaderOption {
                kind: self.loader.kind(),
                recommended: build.version.clone(),
            })
            .into_iter()
            .collect())
    }

    /// The loader for `wish` on `game`: [`Loader::Vanilla`] without asking anyone, or the
    /// loader the service supports for `game`, with its newest stable build.
    ///
    /// # Errors
    /// Returns [`ResolveLoaderError::Choice`] when no loader supports `game`,
    /// [`ResolveLoaderError::NoStableBuild`] when the loader has no stable build for it, and
    /// [`ResolveLoaderError::Service`] when the service fails.
    pub async fn execute(
        &self,
        game: &VersionId,
        wish: LoaderWish,
    ) -> Result<Loader, ResolveLoaderError> {
        if wish == LoaderWish::NoMods || wish == LoaderWish::Specific(LoaderKind::Vanilla) {
            return Ok(Loader::Vanilla);
        }
        let builds = self.loader.builds(game).await?;
        let available: &[LoaderKind] = if builds.is_empty() {
            &[]
        } else {
            &[self.loader.kind()]
        };
        match choose_loader(wish, game, available)? {
            LoaderKind::Vanilla => Ok(Loader::Vanilla),
            LoaderKind::Fabric => {
                let build = latest_stable_build(&builds)
                    .ok_or_else(|| ResolveLoaderError::NoStableBuild { game: game.clone() })?;
                Ok(Loader::Fabric {
                    loader_version: build.version.clone(),
                })
            }
        }
    }
}

/// Why no loader could be resolved.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ResolveLoaderError {
    /// No loader supports the Minecraft version.
    #[error(transparent)]
    Choice(#[from] ChooseLoaderError),
    /// The loader supports the version but publishes no stable build for it.
    #[error("the loader has no stable build for Minecraft {game}")]
    NoStableBuild {
        /// The Minecraft version.
        game: VersionId,
    },
    /// The loader service failed.
    #[error(transparent)]
    Service(#[from] LoaderError),
}

#[cfg(test)]
#[path = "resolve_loader_tests.rs"]
mod tests;
