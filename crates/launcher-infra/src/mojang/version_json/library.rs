//! Conversion of libraries into domain types.

use std::collections::BTreeMap;

use launcher_domain::integrity::Sha1Hex;
use launcher_domain::relative_path::RelativePath;
use launcher_domain::version::library::{Library, LibraryArtifact, NativeClassifier};
use launcher_domain::version::maven::MavenCoordinates;
use launcher_domain::version::rules::OsName;

use super::VersionJsonError;
use super::dto::{ArtifactDto, LibraryDto};
use super::rules::to_rules;

/// Repository of entries that have neither `downloads` nor `url`, as in the official launcher.
const DEFAULT_LIBRARY_REPOSITORY: &str = "https://libraries.minecraft.net/";

pub(super) fn to_libraries(dtos: Vec<LibraryDto>) -> Result<Vec<Library>, VersionJsonError> {
    dtos.into_iter().map(to_library).collect()
}

fn to_library(dto: LibraryDto) -> Result<Library, VersionJsonError> {
    let coordinates =
        MavenCoordinates::parse(&dto.name).map_err(|_| VersionJsonError::InvalidCoordinates)?;
    let (artifact, native_artifacts) = match dto.downloads {
        Some(downloads) => (
            downloads
                .artifact
                .map(|artifact| to_artifact(artifact, &coordinates))
                .transpose()?,
            to_native_artifacts(downloads.classifiers)?,
        ),
        None => (Some(maven_artifact(&dto, &coordinates)?), BTreeMap::new()),
    };
    Ok(Library {
        artifact,
        native_artifacts,
        natives: to_natives(dto.natives),
        extract_excludes: dto
            .extract
            .map(|extract| extract.exclude)
            .unwrap_or_default(),
        rules: to_rules(dto.rules)?,
        coordinates,
    })
}

/// Entries without `downloads` (mod loader profiles) only name a Maven repository; the file
/// path comes from the coordinates.
fn maven_artifact(
    dto: &LibraryDto,
    coordinates: &MavenCoordinates,
) -> Result<LibraryArtifact, VersionJsonError> {
    let repository = dto.url.as_deref().unwrap_or(DEFAULT_LIBRARY_REPOSITORY);
    let path = to_path(&coordinates.artifact_path())?;
    let separator = if repository.ends_with('/') { "" } else { "/" };
    Ok(LibraryArtifact {
        url: format!("{repository}{separator}{path}"),
        path,
        sha1: to_optional_sha1(dto.sha1.as_deref())?,
        size: dto.size,
    })
}

/// Converts a published file; entries without a path use the one of the coordinates.
fn to_artifact(
    dto: ArtifactDto,
    coordinates: &MavenCoordinates,
) -> Result<LibraryArtifact, VersionJsonError> {
    let path = match dto.path {
        Some(path) => to_path(&path)?,
        None => to_path(&coordinates.artifact_path())?,
    };
    Ok(LibraryArtifact {
        path,
        url: dto.url,
        sha1: to_optional_sha1(dto.sha1.as_deref())?,
        size: dto.size,
    })
}

fn to_native_artifacts(
    classifiers: BTreeMap<String, ArtifactDto>,
) -> Result<BTreeMap<String, LibraryArtifact>, VersionJsonError> {
    classifiers
        .into_iter()
        .map(|(classifier, dto)| {
            // A classifier file without a path cannot be placed safely, so it is refused.
            let path = to_path(dto.path.as_deref().ok_or(VersionJsonError::InvalidPath)?)?;
            let artifact = LibraryArtifact {
                path,
                url: dto.url,
                sha1: to_optional_sha1(dto.sha1.as_deref())?,
                size: dto.size,
            };
            Ok((classifier, artifact))
        })
        .collect()
}

fn to_natives(natives: BTreeMap<String, String>) -> Vec<NativeClassifier> {
    natives
        .into_iter()
        .map(|(os, classifier)| NativeClassifier {
            os: OsName::from_mojang(&os),
            classifier,
        })
        .collect()
}

fn to_path(raw: &str) -> Result<RelativePath, VersionJsonError> {
    RelativePath::parse(raw).map_err(|_| VersionJsonError::InvalidPath)
}

fn to_optional_sha1(raw: Option<&str>) -> Result<Option<Sha1Hex>, VersionJsonError> {
    raw.map(|raw| Sha1Hex::parse(raw).map_err(|_| VersionJsonError::InvalidHash))
        .transpose()
}
