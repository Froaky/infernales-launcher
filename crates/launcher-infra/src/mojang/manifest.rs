//! Translation of Mojang's version manifest into domain types.
//!
//! Mojang's wire format is an infrastructure detail, so it is parsed here and never leaks
//! into the domain.

use launcher_app::ports::CatalogError;
use launcher_domain::version::{VersionId, VersionKind, VersionSummary};
use serde::Deserialize;

#[derive(Deserialize)]
struct ManifestDto {
    versions: Vec<VersionDto>,
}

#[derive(Deserialize)]
struct VersionDto {
    id: String,
    #[serde(rename = "type")]
    kind: String,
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
    fn rejects_a_blank_version_id() {
        let body = r#"{ "versions": [ { "id": " ", "type": "release" } ] }"#;

        assert_eq!(parse_manifest(body), Err(CatalogError::InvalidData));
    }
}
