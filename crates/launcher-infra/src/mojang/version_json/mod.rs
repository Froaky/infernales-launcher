//! Translation of a version file (Mojang's `<id>.json`, or a mod loader profile in the same
//! format) into domain types.

mod dto;
mod library;
mod rules;

use launcher_domain::integrity::Sha1Hex;
use launcher_domain::version::VersionId;
use launcher_domain::version::details::{
    AssetIndexRef, Download, JavaRequirement, LoggingConfig, VersionDetails,
};

use dto::{AssetIndexDto, DownloadDto, LoggingDto, VersionDto};

/// Why a version file could not be understood.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum VersionJsonError {
    /// The text is not JSON with the expected shape.
    #[error("the version file is not valid JSON of the expected shape")]
    Syntax,
    /// The version or its parent has an invalid identifier.
    #[error("the version file has an invalid version id")]
    InvalidVersionId,
    /// A library has invalid Maven coordinates.
    #[error("a library has invalid maven coordinates")]
    InvalidCoordinates,
    /// A hash is not a SHA-1 digest.
    #[error("a hash in the version file is not a SHA-1 digest")]
    InvalidHash,
    /// A file path is missing or could leave its folder.
    #[error("a file path in the version file is missing or unsafe")]
    InvalidPath,
    /// A rule has an action other than `allow` or `disallow`.
    #[error("a rule has an unknown action")]
    UnknownRuleAction,
}

/// Parses a version file.
///
/// # Errors
/// Returns a [`VersionJsonError`] describing the first problem found.
pub fn parse_version_json(body: &str) -> Result<VersionDetails, VersionJsonError> {
    let dto: VersionDto = serde_json::from_str(body).map_err(|_| VersionJsonError::Syntax)?;
    Ok(VersionDetails {
        id: to_version_id(&dto.id)?,
        inherits_from: dto
            .inherits_from
            .as_deref()
            .map(to_version_id)
            .transpose()?,
        main_class: dto.main_class,
        java: dto.java_version.map(|java| JavaRequirement {
            component: java.component,
            major_version: java.major_version,
        }),
        client: dto
            .downloads
            .and_then(|downloads| downloads.client)
            .map(to_download)
            .transpose()?,
        client_owner: None,
        asset_index: dto.asset_index.map(to_asset_index).transpose()?,
        logging: dto.logging.map(to_logging).transpose()?.flatten(),
        libraries: library::to_libraries(dto.libraries)?,
        arguments: rules::to_arguments(dto.arguments, dto.minecraft_arguments.as_deref())?,
    })
}

fn to_version_id(raw: &str) -> Result<VersionId, VersionJsonError> {
    VersionId::parse(raw).map_err(|_| VersionJsonError::InvalidVersionId)
}

fn to_download(dto: DownloadDto) -> Result<Download, VersionJsonError> {
    Ok(Download {
        sha1: Sha1Hex::parse(&dto.sha1).map_err(|_| VersionJsonError::InvalidHash)?,
        url: dto.url,
        size: dto.size,
    })
}

fn to_asset_index(dto: AssetIndexDto) -> Result<AssetIndexRef, VersionJsonError> {
    Ok(AssetIndexRef {
        id: dto.id,
        download: to_download(dto.download)?,
    })
}

fn to_logging(dto: LoggingDto) -> Result<Option<LoggingConfig>, VersionJsonError> {
    dto.client
        .map(|client| {
            Ok(LoggingConfig {
                argument: client.argument,
                file_id: client.file.id,
                download: to_download(client.file.download)?,
            })
        })
        .transpose()
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
