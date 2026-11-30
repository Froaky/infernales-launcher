//! Tauri commands. Thin on purpose: convert data, call a use case, convert the result.
//!
//! The contract (names, inputs, outputs and events) is described in the README of
//! `src-tauri`.

pub mod account;
pub mod instances;
pub mod operations;

use launcher_app::usecases::ListVersions;
use launcher_domain::version::VersionKind;
use launcher_infra::mojang::MojangVersionCatalog;
use tauri::State;

use crate::dto::{VersionDto, VersionKindDto};
use crate::error::UiError;

/// The list-versions use case wired to the real Mojang adapter.
pub type VersionLister = ListVersions<MojangVersionCatalog>;

/// Lists the installable versions; only stable releases when `kinds` is omitted.
// Tauri hands managed state over by value, so the lint cannot be satisfied here.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
pub async fn list_versions(
    lister: State<'_, VersionLister>,
    kinds: Option<Vec<VersionKindDto>>,
) -> Result<Vec<VersionDto>, UiError> {
    let kinds: Vec<VersionKind> = kinds.map_or_else(
        || vec![VersionKind::Release],
        |kinds| kinds.into_iter().map(VersionKind::from).collect(),
    );
    let versions = lister.execute(&kinds).await?;
    Ok(versions.into_iter().map(VersionDto::from).collect())
}

/// Placeholder of a command whose contract is published but whose use case is not wired yet.
/// It consumes the input so every signature stays as published.
// It goes away, in this same milestone, as soon as every command calls its use case.
#[allow(clippy::needless_pass_by_value)]
fn not_wired<I, T>(input: I) -> Result<T, UiError> {
    drop(input);
    Err(UiError::plain("app.unknown_error"))
}
