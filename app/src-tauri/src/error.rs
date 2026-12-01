//! Errors that cross the IPC boundary: translation keys, never text.
//!
//! Every error of the core becomes a [`UiError`] whose `code` is a key of `es.json` and
//! `en.json`. The matches have no catch-all arm, so a new error variant does not compile until
//! it has a code. The codes are listed in the README of `src-tauri`.

mod launch;
mod library;
mod loader;
mod mods;
mod settings;
mod tuning;

use std::collections::BTreeMap;

use launcher_app::ports::CatalogError;
use serde::Serialize;
use ts_rs::TS;

/// An error the UI can translate: `code` is a translation key, `params` fill its placeholders.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct UiError {
    /// Translation key, such as `catalog.unreachable`.
    pub code: String,
    /// Values for the placeholders of the translation.
    pub params: BTreeMap<String, String>,
}

impl UiError {
    /// An error without placeholders.
    pub(crate) fn plain(code: &str) -> Self {
        Self {
            code: code.to_owned(),
            params: BTreeMap::new(),
        }
    }

    /// An error with the placeholders `params`.
    pub(crate) fn with(code: &str, params: &[(&str, String)]) -> Self {
        Self {
            code: code.to_owned(),
            params: params
                .iter()
                .map(|(name, value)| ((*name).to_owned(), value.clone()))
                .collect(),
        }
    }

    /// The same error with one more placeholder.
    pub(crate) fn and(mut self, name: &str, value: String) -> Self {
        self.params.insert(name.to_owned(), value);
        self
    }
}

impl From<CatalogError> for UiError {
    fn from(error: CatalogError) -> Self {
        match error {
            CatalogError::Unreachable => Self::plain("catalog.unreachable"),
            CatalogError::InvalidData => Self::plain("catalog.invalid_data"),
            CatalogError::HostNotAllowed { host } => {
                Self::with("catalog.host_not_allowed", &[("host", host)])
            }
        }
    }
}

#[cfg(test)]
#[path = "error_tests.rs"]
mod tests;
