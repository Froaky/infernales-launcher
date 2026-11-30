use std::collections::BTreeSet;

use launcher_app::activity::{Busy, UnknownOperation};
use launcher_app::ports::{
    AccountStoreError, AssetIndexError, DownloadError, InstanceStoreError, NativesError,
    ProcessError, RuntimeSourceError, StorageError, VersionSourceError,
};
use launcher_app::usecases::{
    ConfirmationRequired, DeleteInstanceError, InstallError, LaunchGameError, PlayError,
    ResolveError, RuntimeInstallError,
};
use launcher_domain::account::PlayerNameError;
use launcher_domain::install::layout::UnsafeName;
use launcher_domain::instance::{InstanceNameError, InvalidInstanceId};
use launcher_domain::launch::{LaunchError, MemoryError};
use launcher_domain::relative_path::RelativePath;
use launcher_domain::version::{VersionId, VersionIdError};

use super::*;

const ES: &str = include_str!("../../ui/src/lib/i18n/es.json");
const EN: &str = include_str!("../../ui/src/lib/i18n/en.json");

fn path(raw: &str) -> RelativePath {
    RelativePath::parse(raw).unwrap()
}

fn download(error: DownloadError) -> UiError {
    InstallError::Download {
        path: path("shared/libraries/a.jar"),
        error,
    }
    .into()
}

/// One sample of every error the UI can receive, with the code it must get.
// A table, read row by row: splitting it would only hide which codes are covered.
#[allow(clippy::too_many_lines)]
fn every_error() -> Vec<(UiError, &'static str)> {
    let host = || "evil.net".to_owned();
    vec![
        (CatalogError::Unreachable.into(), "catalog.unreachable"),
        (CatalogError::InvalidData.into(), "catalog.invalid_data"),
        (
            CatalogError::HostNotAllowed { host: host() }.into(),
            "catalog.host_not_allowed",
        ),
        (InstanceStoreError::NotFound.into(), "instance.not_found"),
        (InstanceStoreError::Corrupt.into(), "instance.corrupt"),
        (
            InstanceStoreError::UnsupportedSchema { version: 9 }.into(),
            "instance.unsupported_schema",
        ),
        (InstanceStoreError::Storage.into(), "storage.failed"),
        (AccountStoreError::Corrupt.into(), "account.corrupt"),
        (
            AccountStoreError::UnsupportedSchema { version: 9 }.into(),
            "account.unsupported_schema",
        ),
        (AccountStoreError::Storage.into(), "storage.failed"),
        (StorageError.into(), "storage.failed"),
        (InstanceNameError::Empty.into(), "instance.name_empty"),
        (
            InstanceNameError::TooLong { max: 32 }.into(),
            "instance.name_too_long",
        ),
        (
            InstanceNameError::InvalidCharacter { character: ':' }.into(),
            "instance.name_invalid_character",
        ),
        (InstanceNameError::Reserved.into(), "instance.name_reserved"),
        (
            MemoryError { maximum_mb: 1 }.into(),
            "instance.invalid_memory",
        ),
        (VersionIdError::Empty.into(), "version.invalid_id"),
        (
            VersionIdError::SurroundingWhitespace.into(),
            "version.invalid_id",
        ),
        (InvalidInstanceId.into(), "instance.not_found"),
        (
            PlayerNameError::InvalidLength { length: 2 }.into(),
            "account.name_length",
        ),
        (
            PlayerNameError::InvalidCharacter { character: '-' }.into(),
            "account.name_invalid_character",
        ),
        (
            ConfirmationRequired.into(),
            "instance.confirmation_required",
        ),
        (UnknownOperation.into(), "operation.not_found"),
        (Busy::OperationRunning.into(), "operation.already_running"),
        (Busy::GameRunning.into(), "game.already_running"),
        (
            DeleteInstanceError::Busy(Busy::GameRunning).into(),
            "game.already_running",
        ),
        (
            DeleteInstanceError::Store(InstanceStoreError::NotFound).into(),
            "instance.not_found",
        ),
        (PlayError::AccountMissing.into(), "account.missing"),
        (PlayError::Cancelled.into(), "operation.cancelled"),
        (
            PlayError::Instance(InstanceStoreError::Corrupt).into(),
            "instance.corrupt",
        ),
        (
            PlayError::Account(AccountStoreError::Corrupt).into(),
            "account.corrupt",
        ),
        (
            PlayError::UnsafeName(UnsafeName {
                name: "..".to_owned(),
            })
            .into(),
            "launch.unsafe_name",
        ),
        (PlayError::Process(ProcessError::Io).into(), "process.io"),
        (
            ProcessError::ExecutableMissing.into(),
            "process.java_missing",
        ),
        (
            ProcessError::NotExecutable.into(),
            "process.java_not_executable",
        ),
        (ProcessError::StartFailed.into(), "process.start_failed"),
        (
            ResolveError::InheritanceCycle.into(),
            "version.invalid_inheritance",
        ),
        (
            ResolveError::InheritanceTooDeep.into(),
            "version.invalid_inheritance",
        ),
        (
            VersionSourceError::NotFound {
                id: VersionId::parse("9.9").unwrap(),
            }
            .into(),
            "version.not_found",
        ),
        (
            VersionSourceError::Unreachable.into(),
            "version.unreachable",
        ),
        (
            VersionSourceError::HashMismatch.into(),
            "version.hash_mismatch",
        ),
        (
            VersionSourceError::InvalidData.into(),
            "version.invalid_data",
        ),
        (
            VersionSourceError::HostNotAllowed { host: host() }.into(),
            "network.host_not_allowed",
        ),
        (
            download(DownloadError::HostNotAllowed { host: host() }),
            "network.host_not_allowed",
        ),
        (download(DownloadError::InvalidUrl), "download.invalid_url"),
        (
            download(DownloadError::RedirectRefused),
            "download.redirect_refused",
        ),
        (download(DownloadError::NotFound), "download.not_found"),
        (
            download(DownloadError::Rejected { status: 403 }),
            "download.rejected",
        ),
        (
            download(DownloadError::ServerError { status: 503 }),
            "download.server_error",
        ),
        (
            download(DownloadError::RateLimited { retry_after: None }),
            "download.rate_limited",
        ),
        (download(DownloadError::Interrupted), "download.interrupted"),
        (
            download(DownloadError::HashMismatch),
            "download.hash_mismatch",
        ),
        (
            download(DownloadError::SizeMismatch),
            "download.size_mismatch",
        ),
        (
            download(DownloadError::ChecksumUnavailable),
            "download.checksum_unavailable",
        ),
        (download(DownloadError::Storage), "storage.failed"),
        (download(DownloadError::Cancelled), "operation.cancelled"),
        (InstallError::Cancelled.into(), "operation.cancelled"),
        (InstallError::Storage(StorageError).into(), "storage.failed"),
        (
            RuntimeInstallError::NotPublished {
                component: "jre".to_owned(),
            }
            .into(),
            "runtime.not_published",
        ),
        (RuntimeInstallError::Cancelled.into(), "operation.cancelled"),
        (
            RuntimeSourceError::Unreachable.into(),
            "runtime.unreachable",
        ),
        (
            RuntimeSourceError::HashMismatch.into(),
            "runtime.hash_mismatch",
        ),
        (
            RuntimeSourceError::InvalidData.into(),
            "runtime.invalid_data",
        ),
        (
            RuntimeSourceError::HostNotAllowed { host: host() }.into(),
            "network.host_not_allowed",
        ),
        (AssetIndexError::Unreachable.into(), "assets.unreachable"),
        (AssetIndexError::HashMismatch.into(), "assets.hash_mismatch"),
        (AssetIndexError::InvalidData.into(), "assets.invalid_data"),
        (
            AssetIndexError::HostNotAllowed { host: host() }.into(),
            "network.host_not_allowed",
        ),
        (
            NativesError::TooLarge {
                archive: path("a.jar"),
            }
            .into(),
            "natives.invalid_archive",
        ),
        (NativesError::Storage.into(), "storage.failed"),
        (
            LaunchError::MissingVariable {
                name: "x".to_owned(),
            }
            .into(),
            "launch.missing_variable",
        ),
        (
            LaunchError::UnsupportedAssets.into(),
            "launch.unsupported_version",
        ),
        (
            LaunchGameError::Storage(StorageError).into(),
            "storage.failed",
        ),
        (
            LaunchGameError::Launch(LaunchError::UnsupportedAssets).into(),
            "launch.unsupported_version",
        ),
    ]
}

#[test]
fn maps_every_error_to_its_code() {
    for (error, code) in every_error() {
        assert_eq!(error.code, code, "{error:?}");
    }
}

#[test]
fn every_code_is_translated_in_both_languages() {
    let keys = |json: &str| -> BTreeSet<String> {
        let parsed: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(json).unwrap();
        parsed.keys().cloned().collect()
    };
    let (es, en) = (keys(ES), keys(EN));
    let mut codes: BTreeSet<String> = every_error()
        .into_iter()
        .map(|(error, _)| error.code)
        .collect();
    // Codes the commands produce directly, without an error type.
    for direct in [
        "app.unknown_error",
        "game.not_running",
        "operation.not_found",
    ] {
        codes.insert(direct.to_owned());
    }

    for code in &codes {
        assert!(es.contains(code), "{code} is missing in es.json");
        assert!(en.contains(code), "{code} is missing in en.json");
    }
}

#[test]
fn names_the_file_that_failed_and_its_status() {
    let error = download(DownloadError::ServerError { status: 503 });

    assert_eq!(
        error.params.get("file").map(String::as_str),
        Some("shared/libraries/a.jar")
    );
    assert_eq!(error.params.get("status").map(String::as_str), Some("503"));
}

#[test]
fn tells_the_limits_of_memory_and_player_names() {
    let memory = UiError::from(MemoryError { maximum_mb: 1 });
    let name = UiError::from(PlayerNameError::InvalidLength { length: 2 });

    assert_eq!(memory.params.get("min").map(String::as_str), Some("512"));
    assert_eq!(
        memory.params.get("max").map(String::as_str),
        Some("1048576")
    );
    assert_eq!(name.params.get("min").map(String::as_str), Some("3"));
    assert_eq!(name.params.get("max").map(String::as_str), Some("16"));
}

#[test]
fn carries_the_refused_host_as_a_parameter() {
    let error = UiError::from(CatalogError::HostNotAllowed {
        host: "evil.net".to_owned(),
    });

    assert_eq!(error.code, "catalog.host_not_allowed");
    assert_eq!(
        error.params.get("host").map(String::as_str),
        Some("evil.net")
    );
}
