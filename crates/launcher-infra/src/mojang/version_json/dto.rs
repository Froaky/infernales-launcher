//! Wire format of a version file, as Mojang and mod loader metadata services publish it.
//!
//! Unknown fields are ignored on purpose (no `deny_unknown_fields`), so a new field from Mojang
//! does not break the launcher.

use std::collections::BTreeMap;

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct VersionDto {
    pub id: String,
    pub inherits_from: Option<String>,
    pub main_class: Option<String>,
    pub java_version: Option<JavaVersionDto>,
    pub downloads: Option<VersionDownloadsDto>,
    pub asset_index: Option<AssetIndexDto>,
    pub logging: Option<LoggingDto>,
    #[serde(default)]
    pub libraries: Vec<LibraryDto>,
    pub minecraft_arguments: Option<String>,
    pub arguments: Option<ArgumentsDto>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct JavaVersionDto {
    pub component: String,
    pub major_version: u32,
}

#[derive(Deserialize)]
pub(super) struct VersionDownloadsDto {
    pub client: Option<DownloadDto>,
}

#[derive(Deserialize)]
pub(super) struct DownloadDto {
    pub url: String,
    pub sha1: String,
    pub size: u64,
}

#[derive(Deserialize)]
pub(super) struct AssetIndexDto {
    pub id: String,
    #[serde(flatten)]
    pub download: DownloadDto,
}

#[derive(Deserialize)]
pub(super) struct LoggingDto {
    pub client: Option<LoggingClientDto>,
}

#[derive(Deserialize)]
pub(super) struct LoggingClientDto {
    pub argument: String,
    pub file: LoggingFileDto,
}

#[derive(Deserialize)]
pub(super) struct LoggingFileDto {
    pub id: String,
    #[serde(flatten)]
    pub download: DownloadDto,
}

#[derive(Deserialize)]
pub(super) struct LibraryDto {
    pub name: String,
    pub downloads: Option<LibraryDownloadsDto>,
    /// Maven repository of entries without `downloads` (mod loader profiles).
    pub url: Option<String>,
    pub sha1: Option<String>,
    pub size: Option<u64>,
    #[serde(default)]
    pub natives: BTreeMap<String, String>,
    pub extract: Option<ExtractDto>,
    #[serde(default)]
    pub rules: Vec<RuleDto>,
}

#[derive(Deserialize)]
pub(super) struct LibraryDownloadsDto {
    pub artifact: Option<ArtifactDto>,
    #[serde(default)]
    pub classifiers: BTreeMap<String, ArtifactDto>,
}

#[derive(Deserialize)]
pub(super) struct ArtifactDto {
    pub path: Option<String>,
    pub url: String,
    pub sha1: Option<String>,
    pub size: Option<u64>,
}

#[derive(Deserialize)]
pub(super) struct ExtractDto {
    #[serde(default)]
    pub exclude: Vec<String>,
}

#[derive(Deserialize)]
pub(super) struct RuleDto {
    pub action: String,
    pub os: Option<OsDto>,
    #[serde(default)]
    pub features: BTreeMap<String, bool>,
}

#[derive(Deserialize)]
pub(super) struct OsDto {
    pub name: Option<String>,
    pub arch: Option<String>,
    pub version: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct ArgumentsDto {
    #[serde(default)]
    pub game: Vec<ArgumentDto>,
    #[serde(default)]
    pub jvm: Vec<ArgumentDto>,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub(super) enum ArgumentDto {
    Plain(String),
    Conditional {
        rules: Vec<RuleDto>,
        value: ValueDto,
    },
}

/// Mojang writes a single value as a string and several as a list.
#[derive(Deserialize)]
#[serde(untagged)]
pub(super) enum ValueDto {
    One(String),
    Many(Vec<String>),
}
