//! Errors that cross the IPC boundary: translation keys, never text.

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
}

impl From<CatalogError> for UiError {
    fn from(error: CatalogError) -> Self {
        match error {
            CatalogError::Unreachable => Self::plain("catalog.unreachable"),
            CatalogError::InvalidData => Self::plain("catalog.invalid_data"),
            CatalogError::HostNotAllowed { host } => Self {
                code: "catalog.host_not_allowed".to_owned(),
                params: BTreeMap::from([("host".to_owned(), host)]),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_an_unreachable_catalog_to_its_translation_key() {
        let error = UiError::from(CatalogError::Unreachable);

        assert_eq!(error, UiError::plain("catalog.unreachable"));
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
}
