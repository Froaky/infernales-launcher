use std::collections::BTreeSet;

use launcher_app::activity::{Busy, UnknownOperation};
use launcher_app::ports::{
    AccountStoreError, AssetIndexError, DownloadError, FolderOpenError, GameOptionsError,
    HardwareCorrectionError, IconError, InstanceStoreError, LoaderError, ModSourceError,
    ModsStoreError, NativesError, ProcessError, RuntimeSourceError, SettingsStoreError,
    StorageError, TuningBackupError, VersionSourceError,
};
use launcher_app::usecases::{
    ChangeInstanceError, ConfirmationRequired, CorrectHardwareError, DeleteInstanceError,
    DuplicateInstanceError, InstallError, LaunchGameError, ModsError, OpenInstanceFolderError,
    PlayError, ResolveError, ResolveLoaderError, RuntimeInstallError, TuningError,
};
use launcher_domain::account::PlayerNameError;
use launcher_domain::hardware::InvalidHardware;
use launcher_domain::install::layout::UnsafeName;
use launcher_domain::instance::{InstanceNameError, InvalidInstanceId};
use launcher_domain::launch::{
    JvmArgumentsError, LaunchError, MemoryAdviceError, MemoryError, ResolutionError,
};
use launcher_domain::loader::{ChooseLoaderError, LoaderVersion};
use launcher_domain::mods::{InvalidModId, ProjectId, SkipReason, SkippedMod};
use launcher_domain::relative_path::RelativePath;
use launcher_domain::tuning::TuningValueError;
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
        (
            ChooseLoaderError::NoLoaderForVersion {
                game: VersionId::parse("1.7.10").unwrap(),
            }
            .into(),
            "loader.unsupported_version",
        ),
        (
            ResolveLoaderError::NoStableBuild {
                game: VersionId::parse("1.20.1").unwrap(),
            }
            .into(),
            "loader.no_stable_build",
        ),
        (
            LoaderError::Unsupported {
                game: VersionId::parse("1.20.1").unwrap(),
                build: LoaderVersion::parse("0.20.1").unwrap(),
            }
            .into(),
            "loader.build_unavailable",
        ),
        (LoaderError::Unreachable.into(), "loader.unreachable"),
        (LoaderError::InvalidData.into(), "loader.invalid_data"),
        (
            LoaderError::HostNotAllowed { host: host() }.into(),
            "network.host_not_allowed",
        ),
        (
            ResolveLoaderError::Service(LoaderError::Unreachable).into(),
            "loader.unreachable",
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

/// The errors of instance settings, launcher settings and folders.
// A table, read row by row: splitting it would only hide which codes are covered.
#[allow(clippy::too_many_lines)]
fn every_settings_error() -> Vec<(UiError, &'static str)> {
    vec![
        (
            MemoryAdviceError::OutOfRange {
                error: MemoryError { maximum_mb: 1 },
                highest_mb: 6144,
            }
            .into(),
            "instance.invalid_memory",
        ),
        (
            MemoryAdviceError::AboveComputer { highest_mb: 6144 }.into(),
            "instance.memory_above_computer",
        ),
        (
            JvmArgumentsError::Empty.into(),
            "instance.jvm_argument_empty",
        ),
        (
            JvmArgumentsError::TooLong { max: 256 }.into(),
            "instance.jvm_argument_too_long",
        ),
        (
            JvmArgumentsError::ControlCharacter.into(),
            "instance.jvm_argument_control_character",
        ),
        (
            JvmArgumentsError::MemoryFlag {
                argument: "-Xmx4G".to_owned(),
            }
            .into(),
            "instance.jvm_argument_memory",
        ),
        (
            JvmArgumentsError::TooMany { max: 32 }.into(),
            "instance.jvm_too_many_arguments",
        ),
        (
            ResolutionError {
                width: 1,
                height: 1,
            }
            .into(),
            "instance.invalid_resolution",
        ),
        (
            ChangeInstanceError::Busy(Busy::OperationRunning).into(),
            "operation.already_running",
        ),
        (
            ChangeInstanceError::Memory(MemoryAdviceError::AboveComputer { highest_mb: 1 }).into(),
            "instance.memory_above_computer",
        ),
        (
            ChangeInstanceError::Store(InstanceStoreError::NotFound).into(),
            "instance.not_found",
        ),
        (
            DuplicateInstanceError::Busy(Busy::GameRunning).into(),
            "game.already_running",
        ),
        (
            DuplicateInstanceError::Store(InstanceStoreError::Storage).into(),
            "storage.failed",
        ),
        (
            OpenInstanceFolderError::NotFound.into(),
            "instance.not_found",
        ),
        (OpenInstanceFolderError::Storage.into(), "storage.failed"),
        (
            OpenInstanceFolderError::Open(FolderOpenError::Unavailable).into(),
            "folder.unavailable",
        ),
        (FolderOpenError::Storage.into(), "storage.failed"),
        (SettingsStoreError::Corrupt.into(), "settings.corrupt"),
        (
            SettingsStoreError::UnsupportedSchema { version: 9 }.into(),
            "settings.unsupported_schema",
        ),
        (SettingsStoreError::Storage.into(), "storage.failed"),
    ]
}

/// The errors of mods, one sample of each code.
// A table, read row by row, like the one above.
#[allow(clippy::too_many_lines)]
fn every_mods_error() -> Vec<(UiError, &'static str)> {
    let skipped = |reason| ModsError::NothingToInstall {
        skipped: vec![SkippedMod {
            project: ProjectId::parse("sodium").unwrap(),
            title: Some("Sodium".to_owned()),
            reason,
        }],
    };
    vec![
        (InvalidModId.into(), "mods.invalid_id"),
        (ModSourceError::NotFound.into(), "mods.not_found"),
        (
            ModSourceError::Unreachable.into(),
            "mods.source_unreachable",
        ),
        (
            ModSourceError::RateLimited { retry_after: None }.into(),
            "mods.source_busy",
        ),
        (
            ModSourceError::InvalidData.into(),
            "mods.source_invalid_data",
        ),
        (
            ModSourceError::HostNotAllowed {
                host: "evil.net".to_owned(),
            }
            .into(),
            "network.host_not_allowed",
        ),
        (ModsStoreError::Corrupt.into(), "mods.list_corrupt"),
        (
            ModsStoreError::UnsupportedSchema { version: 9 }.into(),
            "mods.list_unsupported_schema",
        ),
        (ModsStoreError::Storage.into(), "storage.failed"),
        (
            ModsError::Instance(InstanceStoreError::NotFound).into(),
            "instance.not_found",
        ),
        (ModsError::NoLoader.into(), "mods.instance_without_loader"),
        (
            ModsError::Busy(Busy::OperationRunning).into(),
            "operation.already_running",
        ),
        (
            ModsError::Busy(Busy::GameRunning).into(),
            "game.already_running",
        ),
        (ModsError::Files(StorageError).into(), "storage.failed"),
        (
            ModsError::Download {
                path: path("instances/0000000000000001/mods-staging/0-a.jar"),
                error: DownloadError::HashMismatch,
            }
            .into(),
            "download.hash_mismatch",
        ),
        (
            ModsError::UnknownRecipe("x".to_owned()).into(),
            "mods.unknown_recipe",
        ),
        (
            ModsError::NothingToInstall {
                skipped: Vec::new(),
            }
            .into(),
            "mods.nothing_to_install",
        ),
        (skipped(SkipReason::NotFound).into(), "mods.not_found"),
        (
            skipped(SkipReason::NoCompatibleVersion).into(),
            "mods.no_compatible_version",
        ),
        (
            skipped(SkipReason::MissingDependency {
                dependency: "Fabric API".to_owned(),
            })
            .into(),
            "mods.missing_dependency",
        ),
        (
            skipped(SkipReason::Conflict {
                with: "OptiFine".to_owned(),
            })
            .into(),
            "mods.conflict",
        ),
        (skipped(SkipReason::TooLarge).into(), "mods.too_large"),
        (
            skipped(SkipReason::LimitExceeded).into(),
            "mods.limit_exceeded",
        ),
        (
            ModsError::RemovalBlocked(Vec::new()).into(),
            "mods.removal_blocked",
        ),
        (ModsError::NothingToRemove.into(), "mods.nothing_to_remove"),
        (
            ModsError::TooManyRequested { max: 16 }.into(),
            "mods.too_many_requested",
        ),
        (
            ModsError::Icon(IconError::NotAnImage).into(),
            "mods.icon_unavailable",
        ),
        (ModsError::NoIcon.into(), "mods.no_icon"),
        (ModsError::Cancelled.into(), "operation.cancelled"),
        (
            ModsError::UnknownProject(ProjectId::parse("nothing").unwrap()).into(),
            "mods.unknown_project",
        ),
    ]
}

#[test]
fn maps_every_mods_error_to_its_code() {
    for (error, code) in every_mods_error() {
        assert_eq!(error.code, code, "{error:?}");
    }
}

#[test]
fn tells_which_mod_and_why_when_nothing_can_be_installed() {
    let conflict = UiError::from(ModsError::NothingToInstall {
        skipped: vec![SkippedMod {
            project: ProjectId::parse("sodium").unwrap(),
            title: Some("Sodium".to_owned()),
            reason: SkipReason::Conflict {
                with: "OptiFine".to_owned(),
            },
        }],
    });

    assert_eq!(
        conflict.params.get("mod").map(String::as_str),
        Some("Sodium")
    );
    assert_eq!(
        conflict.params.get("with").map(String::as_str),
        Some("OptiFine")
    );
}

#[test]
fn a_download_of_a_mod_names_the_file_that_failed() {
    let error = UiError::from(ModsError::Download {
        path: path("instances/0000000000000001/mods-staging/0-a.jar"),
        error: DownloadError::SizeMismatch,
    });

    assert_eq!(error.code, "download.size_mismatch");
    assert_eq!(
        error.params.get("file").map(String::as_str),
        Some("instances/0000000000000001/mods-staging/0-a.jar")
    );
}

#[test]
fn maps_every_settings_error_to_its_code() {
    for (error, code) in every_settings_error() {
        assert_eq!(error.code, code, "{error:?}");
    }
}

#[test]
fn tells_the_range_this_computer_allows_when_the_memory_is_too_low() {
    let low = UiError::from(MemoryAdviceError::OutOfRange {
        error: MemoryError { maximum_mb: 100 },
        highest_mb: 6144,
    });

    assert_eq!(low.code, "instance.invalid_memory");
    assert_eq!(low.params.get("min").map(String::as_str), Some("512"));
    assert_eq!(low.params.get("max").map(String::as_str), Some("6144"));
}

#[test]
fn tells_the_limits_behind_a_refused_setting() {
    let above = UiError::from(MemoryAdviceError::AboveComputer { highest_mb: 6144 });
    let resolution = UiError::from(ResolutionError {
        width: 1,
        height: 99_999,
    });
    let memory_flag = UiError::from(JvmArgumentsError::MemoryFlag {
        argument: "-Xmx4G".to_owned(),
    });

    assert_eq!(above.params.get("max").map(String::as_str), Some("6144"));
    assert_eq!(
        resolution.params.get("min").map(String::as_str),
        Some("320")
    );
    assert_eq!(
        resolution.params.get("max").map(String::as_str),
        Some("16384")
    );
    assert_eq!(
        memory_flag.params.get("argument").map(String::as_str),
        Some("-Xmx4G")
    );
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
        .chain(every_settings_error())
        .chain(every_mods_error())
        .chain(every_tuning_error())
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
    assert_eq!(memory.params.get("max").map(String::as_str), Some("65536"));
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

/// One sample of every error "My PC" can answer with, with the code it must get.
fn every_tuning_error() -> Vec<(UiError, &'static str)> {
    let mut errors = every_hardware_error();
    errors.extend(every_configuration_error());
    errors
}

fn every_hardware_error() -> Vec<(UiError, &'static str)> {
    vec![
        (InvalidHardware::Name.into(), "hardware.invalid_name"),
        (
            InvalidHardware::TooManyAdapters.into(),
            "hardware.too_many_adapters",
        ),
        (InvalidHardware::Cores.into(), "hardware.invalid_cores"),
        (InvalidHardware::Memory.into(), "hardware.invalid_memory"),
        (InvalidHardware::Screen.into(), "hardware.invalid_screen"),
        (
            CorrectHardwareError::from(HardwareCorrectionError::Corrupt).into(),
            "hardware.corrupt",
        ),
        (
            HardwareCorrectionError::UnsupportedSchema { version: 9 }.into(),
            "hardware.unsupported_schema",
        ),
        (HardwareCorrectionError::Storage.into(), "storage.failed"),
        (
            CorrectHardwareError::Invalid(InvalidHardware::Cores).into(),
            "hardware.invalid_cores",
        ),
    ]
}

fn every_configuration_error() -> Vec<(UiError, &'static str)> {
    vec![
        (
            TuningError::Busy(Busy::GameRunning).into(),
            "game.already_running",
        ),
        (
            TuningError::Instance(InstanceStoreError::NotFound).into(),
            "instance.not_found",
        ),
        (
            TuningError::Options(GameOptionsError::Unreadable).into(),
            "tuning.options_unreadable",
        ),
        (
            TuningError::Options(GameOptionsError::Storage).into(),
            "storage.failed",
        ),
        (
            TuningError::Backup(TuningBackupError::NotFound).into(),
            "tuning.backup_missing",
        ),
        (
            TuningError::Backup(TuningBackupError::Storage).into(),
            "storage.failed",
        ),
        (
            TuningError::Value(TuningValueError::Memory(MemoryError { maximum_mb: 1 })).into(),
            "app.unknown_error",
        ),
        (TuningError::NothingToUndo.into(), "tuning.nothing_to_undo"),
    ]
}

#[test]
fn maps_every_tuning_error_to_its_code() {
    for (error, code) in every_tuning_error() {
        assert_eq!(error.code, code, "{error:?}");
    }
}

#[test]
fn tells_the_limits_behind_a_refused_hardware_correction() {
    let memory = UiError::from(InvalidHardware::Memory);
    let adapters = UiError::from(InvalidHardware::TooManyAdapters);

    assert_eq!(memory.params.get("min").map(String::as_str), Some("256"));
    assert_eq!(
        memory.params.get("max").map(String::as_str),
        Some("4194304")
    );
    assert_eq!(adapters.params.get("max").map(String::as_str), Some("4"));
}
