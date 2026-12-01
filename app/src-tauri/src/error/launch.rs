//! Codes of the errors of installing, preparing and starting the game.

use launcher_app::ports::{
    AssetIndexError, DownloadError, NativesError, ProcessError, RuntimeSourceError,
    VersionSourceError,
};
use launcher_app::usecases::{
    InstallError, LaunchGameError, PlayError, ResolveError, RuntimeInstallError,
};
use launcher_domain::install::layout::UnsafeName;
use launcher_domain::launch::LaunchError;
use launcher_domain::relative_path::RelativePath;

use super::UiError;

fn host_not_allowed(host: String) -> UiError {
    UiError::with("network.host_not_allowed", &[("host", host)])
}

impl From<PlayError> for UiError {
    fn from(error: PlayError) -> Self {
        match error {
            PlayError::Instance(store) => store.into(),
            PlayError::AccountMissing => Self::plain("account.missing"),
            PlayError::Account(store) => store.into(),
            PlayError::Version(resolve) => resolve.into(),
            PlayError::UnsafeName(name) => name.into(),
            PlayError::Launch(launch) => launch.into(),
            PlayError::Process(process) => process.into(),
            PlayError::Cancelled => Self::plain("operation.cancelled"),
        }
    }
}

impl From<LaunchGameError> for UiError {
    fn from(error: LaunchGameError) -> Self {
        match error {
            LaunchGameError::Launch(launch) => launch.into(),
            LaunchGameError::Install(install) => install.into(),
            LaunchGameError::Runtime(runtime) => runtime.into(),
            LaunchGameError::AssetIndex(index) => index.into(),
            LaunchGameError::Natives(natives) => natives.into(),
            LaunchGameError::Storage(storage) => storage.into(),
            LaunchGameError::UnsafeName(name) => name.into(),
        }
    }
}

impl From<ResolveError> for UiError {
    fn from(error: ResolveError) -> Self {
        match error {
            ResolveError::Source(source) => source.into(),
            ResolveError::InheritanceCycle
            | ResolveError::InheritanceTooDeep
            | ResolveError::Merge(_) => Self::plain("version.invalid_inheritance"),
            ResolveError::Incomplete(_) => Self::plain("version.invalid_data"),
        }
    }
}

impl From<VersionSourceError> for UiError {
    fn from(error: VersionSourceError) -> Self {
        match error {
            VersionSourceError::NotFound { id } => {
                Self::with("version.not_found", &[("id", id.to_string())])
            }
            VersionSourceError::Unreachable => Self::plain("version.unreachable"),
            VersionSourceError::HashMismatch => Self::plain("version.hash_mismatch"),
            VersionSourceError::InvalidData => Self::plain("version.invalid_data"),
            VersionSourceError::HostNotAllowed { host } => host_not_allowed(host),
        }
    }
}

impl From<InstallError> for UiError {
    fn from(error: InstallError) -> Self {
        match error {
            InstallError::UnsafeName(name) => name.into(),
            InstallError::AssetIndex(index) => index.into(),
            InstallError::Storage(storage) => storage.into(),
            InstallError::Download { path, error } => download_error(&path, error),
            InstallError::Cancelled => Self::plain("operation.cancelled"),
        }
    }
}

impl From<RuntimeInstallError> for UiError {
    fn from(error: RuntimeInstallError) -> Self {
        match error {
            RuntimeInstallError::NotPublished { component } => {
                Self::with("runtime.not_published", &[("component", component)])
            }
            RuntimeInstallError::Source(source) => source.into(),
            RuntimeInstallError::UnsafeName(name) => name.into(),
            RuntimeInstallError::Storage(storage) => storage.into(),
            RuntimeInstallError::Download { path, error } => download_error(&path, error),
            RuntimeInstallError::Cancelled => Self::plain("operation.cancelled"),
        }
    }
}

/// A file that could not be downloaded, named by its path relative to the data folder.
pub(super) fn download_error(path: &RelativePath, error: DownloadError) -> UiError {
    let file = path.as_str().to_owned();
    match error {
        DownloadError::HostNotAllowed { host } => host_not_allowed(host),
        DownloadError::InvalidUrl => UiError::plain("download.invalid_url"),
        DownloadError::RedirectRefused => UiError::plain("download.redirect_refused"),
        DownloadError::NotFound => UiError::plain("download.not_found"),
        DownloadError::Rejected { status } => {
            UiError::with("download.rejected", &[("status", status.to_string())])
        }
        DownloadError::ServerError { status } => {
            UiError::with("download.server_error", &[("status", status.to_string())])
        }
        DownloadError::RateLimited { .. } => UiError::plain("download.rate_limited"),
        DownloadError::Interrupted => UiError::plain("download.interrupted"),
        DownloadError::HashMismatch => UiError::plain("download.hash_mismatch"),
        DownloadError::SizeMismatch => UiError::plain("download.size_mismatch"),
        DownloadError::ChecksumUnavailable => UiError::plain("download.checksum_unavailable"),
        DownloadError::Storage => UiError::plain("storage.failed"),
        DownloadError::Cancelled => UiError::plain("operation.cancelled"),
    }
    .and("file", file)
}

impl From<AssetIndexError> for UiError {
    fn from(error: AssetIndexError) -> Self {
        match error {
            AssetIndexError::HostNotAllowed { host } => host_not_allowed(host),
            AssetIndexError::Unreachable => Self::plain("assets.unreachable"),
            AssetIndexError::HashMismatch => Self::plain("assets.hash_mismatch"),
            AssetIndexError::InvalidData => Self::plain("assets.invalid_data"),
        }
    }
}

impl From<RuntimeSourceError> for UiError {
    fn from(error: RuntimeSourceError) -> Self {
        match error {
            RuntimeSourceError::HostNotAllowed { host } => host_not_allowed(host),
            RuntimeSourceError::Unreachable => Self::plain("runtime.unreachable"),
            RuntimeSourceError::HashMismatch => Self::plain("runtime.hash_mismatch"),
            RuntimeSourceError::InvalidData => Self::plain("runtime.invalid_data"),
        }
    }
}

impl From<NativesError> for UiError {
    fn from(error: NativesError) -> Self {
        let archive = match error {
            NativesError::Unreadable { archive }
            | NativesError::UnsafeEntry { archive, .. }
            | NativesError::TooLarge { archive } => archive,
            NativesError::Storage => return Self::plain("storage.failed"),
        };
        Self::with(
            "natives.invalid_archive",
            &[("archive", archive.as_str().to_owned())],
        )
    }
}

impl From<LaunchError> for UiError {
    fn from(error: LaunchError) -> Self {
        match error {
            LaunchError::MissingVariable { name } => {
                Self::with("launch.missing_variable", &[("name", name)])
            }
            LaunchError::UnsupportedAssets => Self::plain("launch.unsupported_version"),
            LaunchError::UnsafeName(name) => name.into(),
        }
    }
}

impl From<UnsafeName> for UiError {
    fn from(error: UnsafeName) -> Self {
        Self::with("launch.unsafe_name", &[("name", error.name)])
    }
}

impl From<ProcessError> for UiError {
    fn from(error: ProcessError) -> Self {
        match error {
            ProcessError::ExecutableMissing => Self::plain("process.java_missing"),
            ProcessError::NotExecutable => Self::plain("process.java_not_executable"),
            ProcessError::StartFailed => Self::plain("process.start_failed"),
            ProcessError::Io => Self::plain("process.io"),
        }
    }
}
