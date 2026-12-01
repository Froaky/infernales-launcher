//! Codes of the errors of mods: searching, planning, installing, updating and removing.

use launcher_app::ports::{ModSourceError, ModsStoreError};
use launcher_app::usecases::ModsError;
use launcher_domain::mods::{InvalidModId, SkipReason, SkippedMod};

use super::UiError;
use super::launch::download_error;

impl From<InvalidModId> for UiError {
    fn from(_: InvalidModId) -> Self {
        Self::plain("mods.invalid_id")
    }
}

impl From<ModSourceError> for UiError {
    fn from(error: ModSourceError) -> Self {
        match error {
            ModSourceError::NotFound => Self::plain("mods.not_found"),
            ModSourceError::Unreachable => Self::plain("mods.source_unreachable"),
            ModSourceError::RateLimited { retry_after } => Self::with(
                "mods.source_busy",
                &[(
                    "seconds",
                    retry_after.map_or(0, |wait| wait.as_secs()).to_string(),
                )],
            ),
            ModSourceError::InvalidData => Self::plain("mods.source_invalid_data"),
            ModSourceError::HostNotAllowed { host } => {
                Self::with("network.host_not_allowed", &[("host", host)])
            }
        }
    }
}

impl From<ModsStoreError> for UiError {
    fn from(error: ModsStoreError) -> Self {
        match error {
            ModsStoreError::Corrupt => Self::plain("mods.list_corrupt"),
            ModsStoreError::UnsupportedSchema { version } => Self::with(
                "mods.list_unsupported_schema",
                &[("version", version.to_string())],
            ),
            ModsStoreError::Storage => Self::plain("storage.failed"),
        }
    }
}

/// Why none of the mods asked for can be installed: the reason of the first one that was left
/// out, with its name, so the message says what to do.
fn nothing_to_install(skipped: &[SkippedMod]) -> UiError {
    let Some(first) = skipped.first() else {
        return UiError::plain("mods.nothing_to_install");
    };
    let name = first
        .title
        .clone()
        .unwrap_or_else(|| first.project.to_string());
    let (code, extra): (&str, Option<(&str, String)>) = match &first.reason {
        SkipReason::NotFound => ("mods.not_found", None),
        SkipReason::NoCompatibleVersion => ("mods.no_compatible_version", None),
        SkipReason::MissingDependency { dependency } => (
            "mods.missing_dependency",
            Some(("dependency", dependency.clone())),
        ),
        SkipReason::Conflict { with } => ("mods.conflict", Some(("with", with.clone()))),
        SkipReason::TooLarge => ("mods.too_large", None),
        SkipReason::LimitExceeded => ("mods.limit_exceeded", None),
    };
    let error = UiError::with(code, &[("mod", name)]);
    match extra {
        Some((key, value)) => error.and(key, value),
        None => error,
    }
}

impl From<ModsError> for UiError {
    fn from(error: ModsError) -> Self {
        match error {
            ModsError::Instance(store) => store.into(),
            ModsError::NoLoader => Self::plain("mods.instance_without_loader"),
            ModsError::Busy(busy) => busy.into(),
            ModsError::Source(source) => source.into(),
            ModsError::Store(store) => store.into(),
            ModsError::Files(storage) => storage.into(),
            ModsError::Download { path, error } => download_error(&path, error),
            ModsError::UnknownRecipe(recipe) => {
                Self::with("mods.unknown_recipe", &[("recipe", recipe)])
            }
            ModsError::NothingToInstall { skipped } => nothing_to_install(&skipped),
            ModsError::RemovalBlocked(_) => Self::plain("mods.removal_blocked"),
            ModsError::NothingToRemove => Self::plain("mods.nothing_to_remove"),
            ModsError::TooManyRequested { max } => {
                Self::with("mods.too_many_requested", &[("max", max.to_string())])
            }
            ModsError::Icon(_) => Self::plain("mods.icon_unavailable"),
            ModsError::NoIcon => Self::plain("mods.no_icon"),
            ModsError::Cancelled => Self::plain("operation.cancelled"),
            ModsError::UnknownProject(project) => {
                Self::with("mods.unknown_project", &[("project", project.to_string())])
            }
        }
    }
}
