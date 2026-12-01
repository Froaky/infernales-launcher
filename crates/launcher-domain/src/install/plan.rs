//! The files an installation needs, each with its source, destination and expected hash.

use std::collections::HashSet;

use crate::integrity::{Sha1Hex, Sha512Hex};
use crate::relative_path::RelativePath;
use crate::version::details::{Download, ResolvedVersion};
use crate::version::library::LibraryArtifact;
use crate::version::rules::Environment;

use super::assets::AssetIndex;
use super::layout::{self, UnsafeName};

/// Extension of the checksum file a Maven repository publishes next to each artifact.
const MAVEN_CHECKSUM_EXTENSION: &str = ".sha1";

/// What a planned file is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileKind {
    /// The client jar of the version.
    Client,
    /// A library for the classpath.
    Library,
    /// An archive of native libraries, kept as a file (extracting it is part of launching).
    Native,
    /// The asset index of the version.
    AssetIndex,
    /// One asset object.
    AssetObject,
    /// The logging configuration.
    LogConfig,
    /// A file of a Java runtime.
    RuntimeFile,
    /// A mod of an instance, downloaded to a staging folder first.
    Mod,
}

/// How the content of a file is checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExpectedHash {
    /// The digest published in the version metadata.
    Published(Sha1Hex),
    /// A SHA-512 digest, which Modrinth publishes for every file of a mod. Much stronger than
    /// SHA-1, so mods are verified with it.
    Sha512(Sha512Hex),
    /// The metadata has no digest (plain Maven entries, such as some of Fabric's). It is read
    /// from the checksum file at `url`, published by the same repository next to the artifact.
    ///
    /// This detects corruption and interrupted downloads, but **not** a compromised
    /// repository: whoever can change the artifact can change its checksum file too.
    MavenChecksum {
        /// Address of the `.sha1` file.
        url: String,
    },
}

/// One file to install.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedFile {
    /// What the file is for.
    pub kind: FileKind,
    /// Download address. Kept as data: it is checked against the allowed hosts when used.
    pub url: String,
    /// Where the file goes, relative to the data folder.
    pub destination: RelativePath,
    /// How the content is checked.
    pub hash: ExpectedHash,
    /// Expected size in bytes, when published.
    pub size: Option<u64>,
}

/// Every file an installation needs, without repetitions, in a stable order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InstallPlan {
    files: Vec<PlannedFile>,
    destinations: HashSet<RelativePath>,
}

impl InstallPlan {
    /// The files of `version` in `environment`: the client jar, the libraries allowed on this
    /// system (native archives included, not extracted), the asset index and the logging
    /// configuration. Asset objects are added with [`InstallPlan::with_assets`] once the
    /// index has been read.
    ///
    /// # Errors
    /// Returns [`UnsafeName`] when a name in the metadata cannot be used as a path.
    pub fn for_version(
        version: &ResolvedVersion,
        environment: &Environment,
    ) -> Result<Self, UnsafeName> {
        let mut plan = Self::default();
        if let Some(client) = &version.client {
            let destination = layout::client_jar(&version.client_version)?;
            plan.push(published(FileKind::Client, client, destination));
        }
        for library in version.libraries_for(environment) {
            if let Some(artifact) = &library.artifact {
                plan.push(library_file(FileKind::Library, artifact)?);
            }
            if let Some(artifact) = library.native_artifact(environment) {
                plan.push(library_file(FileKind::Native, artifact)?);
            }
        }
        if let Some(index) = &version.asset_index {
            let destination = layout::asset_index(&index.id)?;
            plan.push(published(
                FileKind::AssetIndex,
                &index.download,
                destination,
            ));
        }
        if let Some(logging) = &version.logging {
            let destination = layout::log_config(&logging.file_id)?;
            plan.push(published(
                FileKind::LogConfig,
                &logging.download,
                destination,
            ));
        }
        Ok(plan)
    }

    /// This plan plus every object of `index`. Objects shared by several names appear once.
    ///
    /// # Errors
    /// Returns [`UnsafeName`] if an object path cannot be built (it never happens with a
    /// valid hash).
    pub fn with_assets(mut self, index: &AssetIndex) -> Result<Self, UnsafeName> {
        for object in &index.objects {
            self.push(PlannedFile {
                kind: FileKind::AssetObject,
                url: object.url(),
                destination: layout::asset_object(object.hash)?,
                hash: ExpectedHash::Published(object.hash),
                size: Some(object.size),
            });
        }
        Ok(self)
    }

    /// The planned files.
    #[must_use]
    pub fn files(&self) -> &[PlannedFile] {
        &self.files
    }

    /// The asset index file, when the version has one.
    #[must_use]
    pub fn asset_index_file(&self) -> Option<&PlannedFile> {
        self.files
            .iter()
            .find(|file| file.kind == FileKind::AssetIndex)
    }

    /// Adds `file` unless another file already goes to the same destination.
    fn push(&mut self, file: PlannedFile) {
        if self.destinations.insert(file.destination.clone()) {
            self.files.push(file);
        }
    }
}

fn published(kind: FileKind, download: &Download, destination: RelativePath) -> PlannedFile {
    PlannedFile {
        kind,
        url: download.url.clone(),
        destination,
        hash: ExpectedHash::Published(download.sha1),
        size: Some(download.size),
    }
}

fn library_file(kind: FileKind, artifact: &LibraryArtifact) -> Result<PlannedFile, UnsafeName> {
    let hash = match artifact.sha1 {
        Some(sha1) => ExpectedHash::Published(sha1),
        None => ExpectedHash::MavenChecksum {
            url: format!("{}{MAVEN_CHECKSUM_EXTENSION}", artifact.url),
        },
    };
    Ok(PlannedFile {
        kind,
        url: artifact.url.clone(),
        destination: layout::library(&artifact.path)?,
        hash,
        size: artifact.size,
    })
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;
