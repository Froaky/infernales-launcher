//! Fake [`ModLoaderInstaller`] that answers from memory.

use std::collections::BTreeMap;

use launcher_domain::loader::{LoaderBuild, LoaderKind, LoaderVersion};
use launcher_domain::relative_path::RelativePath;
use launcher_domain::version::VersionId;
use launcher_domain::version::details::VersionDetails;
use launcher_domain::version::library::{Library, LibraryArtifact};
use launcher_domain::version::maven::MavenCoordinates;

use crate::ports::{LoaderError, ModLoaderInstaller};

/// Main class the fake profiles launch, the one Fabric uses.
pub const FAKE_MAIN_CLASS: &str = "net.fabricmc.loader.impl.launch.knot.KnotClient";
/// Where the fake profiles say their library is (an allowed host, so a real downloader
/// accepts the address).
pub const FAKE_LIBRARY_REPOSITORY: &str = "https://maven.fabricmc.net/";

/// A [`ModLoaderInstaller`] for a fixed set of game versions and builds.
#[derive(Debug, Clone)]
pub struct InMemoryModLoader {
    kind: LoaderKind,
    games: Vec<VersionId>,
    builds: Vec<LoaderBuild>,
    failure: Option<LoaderError>,
}

impl InMemoryModLoader {
    /// A loader of `kind` that supports `games` with `builds` (newest first).
    #[must_use]
    pub fn new(kind: LoaderKind, games: Vec<VersionId>, builds: Vec<LoaderBuild>) -> Self {
        Self {
            kind,
            games,
            builds,
            failure: None,
        }
    }

    /// A loader whose every call fails with `error`.
    #[must_use]
    pub fn failing(kind: LoaderKind, error: LoaderError) -> Self {
        Self {
            failure: Some(error),
            ..Self::new(kind, Vec::new(), Vec::new())
        }
    }

    fn check(&self) -> Result<(), LoaderError> {
        self.failure.clone().map_or(Ok(()), Err)
    }

    fn supports(&self, game: &VersionId) -> bool {
        self.games.contains(game)
    }

    fn profile_of(
        &self,
        game: &VersionId,
        build: &LoaderVersion,
    ) -> Result<VersionDetails, LoaderError> {
        let unsupported = || LoaderError::Unsupported {
            game: game.clone(),
            build: build.clone(),
        };
        let known = self.builds.iter().any(|listed| &listed.version == build);
        if !self.supports(game) || !known {
            return Err(unsupported());
        }
        let id = self.kind.profile_id(game, build).ok_or_else(unsupported)?;
        Ok(VersionDetails {
            id,
            inherits_from: Some(game.clone()),
            main_class: Some(FAKE_MAIN_CLASS.to_owned()),
            java: None,
            client: None,
            client_owner: None,
            asset_index: None,
            logging: None,
            libraries: vec![fake_library(build)?],
            arguments: None,
        })
    }
}

/// The loader jar, without a published hash (like the real Fabric profile).
fn fake_library(build: &LoaderVersion) -> Result<Library, LoaderError> {
    let coordinates = MavenCoordinates::parse(&format!("net.fabricmc:fabric-loader:{build}"))
        .map_err(|_| LoaderError::InvalidData)?;
    let path =
        RelativePath::parse(&coordinates.artifact_path()).map_err(|_| LoaderError::InvalidData)?;
    Ok(Library {
        artifact: Some(LibraryArtifact {
            url: format!("{FAKE_LIBRARY_REPOSITORY}{}", coordinates.artifact_path()),
            path,
            sha1: None,
            size: None,
        }),
        coordinates,
        natives: Vec::new(),
        native_artifacts: BTreeMap::new(),
        extract_excludes: Vec::new(),
        rules: Vec::new(),
    })
}

impl ModLoaderInstaller for InMemoryModLoader {
    fn kind(&self) -> LoaderKind {
        self.kind
    }

    fn builds(
        &self,
        game: &VersionId,
    ) -> impl Future<Output = Result<Vec<LoaderBuild>, LoaderError>> + Send {
        let answer = self.check().map(|()| {
            if self.supports(game) {
                self.builds.clone()
            } else {
                Vec::new()
            }
        });
        std::future::ready(answer)
    }

    fn profile(
        &self,
        game: &VersionId,
        build: &LoaderVersion,
    ) -> impl Future<Output = Result<VersionDetails, LoaderError>> + Send {
        std::future::ready(self.check().and_then(|()| self.profile_of(game, build)))
    }

    fn game_versions(&self) -> impl Future<Output = Result<Vec<VersionId>, LoaderError>> + Send {
        std::future::ready(self.check().map(|()| self.games.clone()))
    }
}
