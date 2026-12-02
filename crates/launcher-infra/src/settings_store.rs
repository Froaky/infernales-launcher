//! The settings of the launcher on disk: `<data>/settings.json`.
//!
//! Format, version 1 (`docs/ARQUITECTURA.md`, section 14):
//!
//! ```json
//! { "schema_version": 1, "language": "es", "on_game_start": "keep_open" }
//! ```
//!
//! `language` is `es` or `en`; `on_game_start` is `keep_open`, `minimize` or `close`. Any other
//! value makes the file damaged. Unknown fields are ignored, so a newer launcher of the same
//! version can add optional ones.

use std::path::PathBuf;

use launcher_app::ports::{SettingsStore, SettingsStoreError};
use launcher_domain::install::layout;
use launcher_domain::settings::{Language, LauncherSettings, OnGameStart};
use serde::{Deserialize, Serialize};

use crate::files::resolve;
use crate::versioned_json::{DocumentError, Migration, read_document, write_atomically};

/// Current version of `settings.json`.
pub const SETTINGS_SCHEMA_VERSION: u32 = 1;
/// Migrations of `settings.json`: entry `k` turns version `k + 1` into `k + 2`.
const MIGRATIONS: [Migration; 0] = [];

#[derive(Debug, Serialize, Deserialize)]
struct SettingsFile {
    schema_version: u32,
    language: String,
    on_game_start: String,
}

impl SettingsFile {
    fn settings(&self) -> Result<LauncherSettings, SettingsStoreError> {
        Ok(LauncherSettings {
            language: Language::from_code(&self.language).ok_or(SettingsStoreError::Corrupt)?,
            on_game_start: OnGameStart::from_code(&self.on_game_start)
                .ok_or(SettingsStoreError::Corrupt)?,
        })
    }
}

impl From<&LauncherSettings> for SettingsFile {
    fn from(settings: &LauncherSettings) -> Self {
        Self {
            schema_version: SETTINGS_SCHEMA_VERSION,
            language: settings.language.code().to_owned(),
            on_game_start: settings.on_game_start.code().to_owned(),
        }
    }
}

/// [`SettingsStore`] over `<data>/settings.json`.
#[derive(Debug, Clone)]
pub struct JsonSettingsStore {
    root: PathBuf,
}

impl JsonSettingsStore {
    /// A store under the data folder `root`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn path(&self) -> Result<PathBuf, SettingsStoreError> {
        let relative = layout::settings_file().map_err(|_| SettingsStoreError::Storage)?;
        Ok(resolve(&self.root, &relative))
    }
}

impl SettingsStore for JsonSettingsStore {
    fn load(&self) -> Result<Option<LauncherSettings>, SettingsStoreError> {
        match read_document(&self.path()?, SETTINGS_SCHEMA_VERSION, &MIGRATIONS) {
            Ok(document) => serde_json::from_value::<SettingsFile>(document)
                .map_err(|_| SettingsStoreError::Corrupt)?
                .settings()
                .map(Some),
            Err(DocumentError::Missing) => Ok(None),
            Err(DocumentError::Corrupt) => Err(SettingsStoreError::Corrupt),
            Err(DocumentError::Newer { version }) => {
                Err(SettingsStoreError::UnsupportedSchema { version })
            }
            Err(DocumentError::Storage) => Err(SettingsStoreError::Storage),
        }
    }

    fn save(&self, settings: &LauncherSettings) -> Result<(), SettingsStoreError> {
        match self.load() {
            Err(newer @ SettingsStoreError::UnsupportedSchema { .. }) => return Err(newer),
            Err(SettingsStoreError::Storage) => return Err(SettingsStoreError::Storage),
            // A damaged file only held two choices: saving replaces it.
            Ok(_) | Err(SettingsStoreError::Corrupt) => {}
        }
        let bytes = serde_json::to_vec_pretty(&SettingsFile::from(settings))
            .map_err(|_| SettingsStoreError::Storage)?;
        let path = self.path()?;
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(|_| SettingsStoreError::Storage)?;
        }
        write_atomically(&path, &bytes).map_err(|_| SettingsStoreError::Storage)
    }
}

#[cfg(test)]
mod tests {
    use launcher_app::testing::NEWER_SCHEMA;
    use launcher_app::testing::store_contract::{
        Damage, StoreSubject, check_settings_store_contract,
    };

    use super::*;
    use crate::testing::TempDir;

    fn plant(root: &std::path::Path, content: &str) {
        std::fs::write(root.join("settings.json"), content).unwrap();
    }

    fn read_back(root: &std::path::Path) -> serde_json::Value {
        let text = std::fs::read_to_string(root.join("settings.json")).unwrap();
        serde_json::from_str(&text).unwrap()
    }

    #[test]
    fn honours_the_settings_store_contract() {
        check_settings_store_contract(|| {
            let folder = TempDir::new();
            let root = folder.path().to_path_buf();
            StoreSubject {
                store: JsonSettingsStore::new(&root),
                plant: move |damage| {
                    plant(
                        &root,
                        &match damage {
                            Damage::Corrupt => "{ not json".to_owned(),
                            Damage::NewerSchema => {
                                format!(r#"{{"schema_version": {NEWER_SCHEMA}, "future": 1}}"#)
                            }
                        },
                    );
                },
                keep_alive: folder,
            }
        });
    }

    #[test]
    fn writes_the_documented_format_without_leftovers() {
        let folder = TempDir::new();
        let store = JsonSettingsStore::new(folder.path());

        store
            .save(&LauncherSettings {
                language: Language::English,
                on_game_start: OnGameStart::Minimize,
            })
            .unwrap();

        assert_eq!(
            read_back(folder.path()),
            serde_json::json!({
                "schema_version": 1, "language": "en", "on_game_start": "minimize"
            })
        );
        assert_eq!(folder.files(), ["settings.json"]);
    }

    #[test]
    fn reads_a_file_with_fields_it_does_not_know() {
        let folder = TempDir::new();
        plant(
            folder.path(),
            r#"{"schema_version":1,"language":"es","on_game_start":"close","added_later":true}"#,
        );

        let loaded = JsonSettingsStore::new(folder.path()).load().unwrap();

        assert_eq!(
            loaded,
            Some(LauncherSettings {
                language: Language::Spanish,
                on_game_start: OnGameStart::Close
            })
        );
    }

    #[test]
    fn reads_a_file_saved_with_a_utf8_byte_order_mark() {
        let folder = TempDir::new();
        std::fs::write(
            folder.path().join("settings.json"),
            "\u{feff}{\"schema_version\":1,\"language\":\"en\",\"on_game_start\":\"minimize\"}",
        )
        .unwrap();
        let store = JsonSettingsStore::new(folder.path());

        let loaded = store.load().unwrap();
        store.save(&loaded.unwrap()).unwrap();

        assert_eq!(
            loaded,
            Some(LauncherSettings {
                language: Language::English,
                on_game_start: OnGameStart::Minimize
            })
        );
        let written = std::fs::read(folder.path().join("settings.json")).unwrap();
        assert!(
            !written.starts_with(b"\xEF\xBB\xBF"),
            "the launcher writes no BOM"
        );
    }

    #[test]
    fn treats_unknown_values_as_damage() {
        for content in [
            r#"{"schema_version":1,"language":"fr","on_game_start":"close"}"#,
            r#"{"schema_version":1,"language":"es","on_game_start":"quit"}"#,
            r#"{"schema_version":1,"language":"es"}"#,
            r#"{"schema_version":1,"language":1,"on_game_start":"close"}"#,
            r#"{"language":"es","on_game_start":"close"}"#,
        ] {
            let folder = TempDir::new();
            plant(folder.path(), content);

            assert_eq!(
                JsonSettingsStore::new(folder.path()).load(),
                Err(SettingsStoreError::Corrupt),
                "{content}"
            );
        }
    }
}
