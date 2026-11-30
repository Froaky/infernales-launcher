//! Translation of Mojang's version manifest into domain types.
//!
//! Mojang's wire format is an infrastructure detail, so it is parsed here and never leaks
//! into the domain.

use launcher_app::ports::{CatalogError, VersionSourceError};
use launcher_domain::integrity::Sha1Hex;
use launcher_domain::version::{VersionId, VersionKind, VersionSummary};
use serde::Deserialize;

/// Where Mojang publishes the list of versions.
pub(super) const MANIFEST_URL: &str =
    "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

#[derive(Deserialize)]
struct ManifestDto {
    versions: Vec<VersionDto>,
}

#[derive(Deserialize)]
struct VersionDto {
    id: String,
    #[serde(rename = "type")]
    kind: String,
    url: Option<String>,
    sha1: Option<String>,
}

/// Where the file of one version is published, and its expected digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct VersionFileLocation {
    pub url: String,
    pub sha1: Sha1Hex,
}

/// Finds the file of version `id` in the body of `version_manifest_v2.json`.
pub(super) fn locate_version_file(
    body: &str,
    id: &VersionId,
) -> Result<VersionFileLocation, VersionSourceError> {
    let manifest: ManifestDto =
        serde_json::from_str(body).map_err(|_| VersionSourceError::InvalidData)?;
    let entry = manifest
        .versions
        .into_iter()
        .find(|entry| entry.id == id.as_str())
        .ok_or_else(|| VersionSourceError::NotFound { id: id.clone() })?;
    let (Some(url), Some(sha1)) = (entry.url, entry.sha1) else {
        return Err(VersionSourceError::InvalidData);
    };
    let sha1 = Sha1Hex::parse(&sha1).map_err(|_| VersionSourceError::InvalidData)?;
    Ok(VersionFileLocation { url, sha1 })
}

/// Parses the body of `version_manifest_v2.json`.
///
/// Versions of an unknown kind are skipped so a new Mojang channel does not break the launcher.
pub(super) fn parse_manifest(body: &str) -> Result<Vec<VersionSummary>, CatalogError> {
    let manifest: ManifestDto =
        serde_json::from_str(body).map_err(|_| CatalogError::InvalidData)?;

    let mut versions = Vec::with_capacity(manifest.versions.len());
    for dto in manifest.versions {
        let Some(kind) = kind_from_wire(&dto.kind) else {
            continue;
        };
        let id = VersionId::parse(&dto.id).map_err(|_| CatalogError::InvalidData)?;
        versions.push(VersionSummary { id, kind });
    }
    Ok(versions)
}

fn kind_from_wire(wire: &str) -> Option<VersionKind> {
    match wire {
        "release" => Some(VersionKind::Release),
        "snapshot" => Some(VersionKind::Snapshot),
        "old_beta" => Some(VersionKind::OldBeta),
        "old_alpha" => Some(VersionKind::OldAlpha),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
        "latest": { "release": "1.21.4", "snapshot": "24w10a" },
        "versions": [
            { "id": "24w10a", "type": "snapshot", "url": "https://x/1" },
            { "id": "1.21.4", "type": "release", "url": "https://x/2" },
            { "id": "b1.7.3", "type": "old_beta", "url": "https://x/3" },
            { "id": "a1.0.4", "type": "old_alpha", "url": "https://x/4" }
        ]
    }"#;

    #[test]
    fn maps_every_known_kind_keeping_the_order() {
        let versions = parse_manifest(SAMPLE).unwrap();

        let summary: Vec<(&str, VersionKind)> = versions
            .iter()
            .map(|version| (version.id.as_str(), version.kind))
            .collect();
        assert_eq!(
            summary,
            [
                ("24w10a", VersionKind::Snapshot),
                ("1.21.4", VersionKind::Release),
                ("b1.7.3", VersionKind::OldBeta),
                ("a1.0.4", VersionKind::OldAlpha),
            ]
        );
    }

    #[test]
    fn skips_versions_of_an_unknown_kind() {
        let body = r#"{ "versions": [
            { "id": "1.21.4", "type": "release" },
            { "id": "x", "type": "from_the_future" }
        ] }"#;

        assert_eq!(parse_manifest(body).unwrap().len(), 1);
    }

    #[test]
    fn rejects_text_that_is_not_json() {
        assert_eq!(parse_manifest("<html>"), Err(CatalogError::InvalidData));
    }

    #[test]
    fn rejects_json_without_the_versions_list() {
        assert_eq!(parse_manifest("{}"), Err(CatalogError::InvalidData));
    }

    #[test]
    fn locates_the_file_of_a_version() {
        let body = r#"{ "versions": [ { "id": "1.20.1", "type": "release",
            "url": "https://piston-meta.mojang.com/v1/packages/b5/1.20.1.json",
            "sha1": "b5489b3b37d583dd6d6e6c4b8db4e02784b01efb" } ] }"#;
        let id = VersionId::parse("1.20.1").unwrap();

        let location = locate_version_file(body, &id).unwrap();

        assert_eq!(
            location.url,
            "https://piston-meta.mojang.com/v1/packages/b5/1.20.1.json"
        );
        assert_eq!(
            location.sha1.to_string(),
            "b5489b3b37d583dd6d6e6c4b8db4e02784b01efb"
        );
    }

    #[test]
    fn reports_a_version_that_is_not_in_the_manifest() {
        let id = VersionId::parse("9.9.9").unwrap();

        assert_eq!(
            locate_version_file(SAMPLE, &id),
            Err(VersionSourceError::NotFound { id })
        );
    }

    #[test]
    fn rejects_an_entry_without_a_published_hash() {
        let id = VersionId::parse("1.21.4").unwrap();

        assert_eq!(
            locate_version_file(SAMPLE, &id),
            Err(VersionSourceError::InvalidData)
        );
    }

    #[test]
    fn rejects_a_blank_version_id() {
        let body = r#"{ "versions": [ { "id": " ", "type": "release" } ] }"#;

        assert_eq!(parse_manifest(body), Err(CatalogError::InvalidData));
    }
}
