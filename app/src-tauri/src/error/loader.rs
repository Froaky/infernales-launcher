//! Codes of the errors of mod loaders (Fabric): choosing one for a version and reading its
//! profile.

use launcher_app::ports::LoaderError;
use launcher_app::usecases::ResolveLoaderError;
use launcher_domain::loader::ChooseLoaderError;

use super::UiError;

impl From<ResolveLoaderError> for UiError {
    fn from(error: ResolveLoaderError) -> Self {
        match error {
            ResolveLoaderError::Choice(choice) => choice.into(),
            ResolveLoaderError::NoStableBuild { game } => {
                Self::with("loader.no_stable_build", &[("game", game.to_string())])
            }
            ResolveLoaderError::Service(service) => service.into(),
        }
    }
}

impl From<ChooseLoaderError> for UiError {
    fn from(error: ChooseLoaderError) -> Self {
        match error {
            ChooseLoaderError::NoLoaderForVersion { game } => {
                Self::with("loader.unsupported_version", &[("game", game.to_string())])
            }
        }
    }
}

impl From<LoaderError> for UiError {
    fn from(error: LoaderError) -> Self {
        match error {
            LoaderError::Unsupported { game, build } => Self::with(
                "loader.build_unavailable",
                &[("game", game.to_string()), ("build", build.to_string())],
            ),
            LoaderError::Unreachable => Self::plain("loader.unreachable"),
            LoaderError::InvalidData => Self::plain("loader.invalid_data"),
            LoaderError::HostNotAllowed { host } => {
                Self::with("network.host_not_allowed", &[("host", host)])
            }
        }
    }
}
