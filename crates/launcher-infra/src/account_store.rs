//! The chosen account on disk: `<data>/accounts.json`. Never a token.
//!
//! Format, version 1 (`docs/ARQUITECTURA.md`, section 14):
//!
//! ```json
//! {
//!   "schema_version": 1,
//!   "selected": "Steve",
//!   "accounts": [{ "type": "offline", "name": "Steve" }]
//! }
//! ```
//!
//! The UUID is not stored: it is derived from the name every time.

use std::path::PathBuf;

use launcher_app::ports::{AccountStore, AccountStoreError};
use launcher_domain::account::PlayerName;
use launcher_domain::install::layout;
use serde::{Deserialize, Serialize};

use crate::files::resolve;
use crate::versioned_json::{DocumentError, Migration, read_document, write_atomically};

/// Current version of `accounts.json`.
pub const ACCOUNTS_SCHEMA_VERSION: u32 = 1;
/// Migrations of `accounts.json`: entry `k` turns version `k + 1` into `k + 2`.
const MIGRATIONS: [Migration; 0] = [];

#[derive(Debug, Serialize, Deserialize)]
struct AccountsFile {
    schema_version: u32,
    selected: Option<String>,
    accounts: Vec<AccountFile>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum AccountFile {
    Offline { name: String },
}

impl AccountsFile {
    fn selected_name(&self) -> Result<Option<PlayerName>, AccountStoreError> {
        let Some(selected) = &self.selected else {
            return Ok(None);
        };
        let is_listed = self
            .accounts
            .iter()
            .any(|AccountFile::Offline { name }| name == selected);
        if !is_listed {
            return Err(AccountStoreError::Corrupt);
        }
        PlayerName::parse(selected)
            .map(Some)
            .map_err(|_| AccountStoreError::Corrupt)
    }
}

/// The [`AccountStore`] of the data folder.
#[derive(Debug, Clone)]
pub struct JsonAccountStore {
    root: PathBuf,
}

impl JsonAccountStore {
    /// The account file of the data folder `root`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn path(&self) -> Result<PathBuf, AccountStoreError> {
        let relative = layout::accounts_file().map_err(|_| AccountStoreError::Storage)?;
        Ok(resolve(&self.root, &relative))
    }

    fn read(&self) -> Result<Option<AccountsFile>, AccountStoreError> {
        match read_document(&self.path()?, ACCOUNTS_SCHEMA_VERSION, &MIGRATIONS) {
            Ok(document) => serde_json::from_value(document)
                .map(Some)
                .map_err(|_| AccountStoreError::Corrupt),
            Err(DocumentError::Missing) => Ok(None),
            Err(DocumentError::Corrupt) => Err(AccountStoreError::Corrupt),
            Err(DocumentError::Newer { version }) => {
                Err(AccountStoreError::UnsupportedSchema { version })
            }
            Err(DocumentError::Storage) => Err(AccountStoreError::Storage),
        }
    }
}

impl AccountStore for JsonAccountStore {
    fn load(&self) -> Result<Option<PlayerName>, AccountStoreError> {
        match self.read()? {
            Some(file) => file.selected_name(),
            None => Ok(None),
        }
    }

    fn save(&self, name: &PlayerName) -> Result<(), AccountStoreError> {
        match self.read() {
            Err(newer @ AccountStoreError::UnsupportedSchema { .. }) => return Err(newer),
            Err(AccountStoreError::Storage) => return Err(AccountStoreError::Storage),
            // A damaged file only held a name: choosing a new one replaces it.
            Ok(_) | Err(AccountStoreError::Corrupt) => {}
        }
        let file = AccountsFile {
            schema_version: ACCOUNTS_SCHEMA_VERSION,
            selected: Some(name.as_str().to_owned()),
            accounts: vec![AccountFile::Offline {
                name: name.as_str().to_owned(),
            }],
        };
        let bytes = serde_json::to_vec_pretty(&file).map_err(|_| AccountStoreError::Storage)?;
        let path = self.path()?;
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(|_| AccountStoreError::Storage)?;
        }
        write_atomically(&path, &bytes).map_err(|_| AccountStoreError::Storage)
    }
}

#[cfg(test)]
mod tests {
    use launcher_app::testing::NEWER_SCHEMA;
    use launcher_app::testing::store_contract::{
        Damage, StoreSubject, check_account_store_contract,
    };

    use super::*;
    use crate::testing::TempDir;

    fn plant(root: &std::path::Path, content: &str) {
        std::fs::write(root.join("accounts.json"), content).unwrap();
    }

    #[test]
    fn honours_the_account_store_contract() {
        check_account_store_contract(|| {
            let folder = TempDir::new();
            let root = folder.path().to_path_buf();
            StoreSubject {
                store: JsonAccountStore::new(&root),
                plant: move |damage| match damage {
                    Damage::Corrupt => plant(&root, "\u{0}garbage"),
                    Damage::NewerSchema => plant(
                        &root,
                        &format!(r#"{{"schema_version": {NEWER_SCHEMA}, "accounts": []}}"#),
                    ),
                },
                keep_alive: folder,
            }
        });
    }

    #[test]
    fn writes_the_documented_format_without_any_token() {
        let folder = TempDir::new();
        let store = JsonAccountStore::new(folder.path());

        store.save(&PlayerName::parse("Steve").unwrap()).unwrap();

        let written = std::fs::read_to_string(folder.path().join("accounts.json")).unwrap();
        let document: serde_json::Value = serde_json::from_str(&written).unwrap();
        assert_eq!(
            document,
            serde_json::json!({
                "schema_version": 1,
                "selected": "Steve",
                "accounts": [{ "type": "offline", "name": "Steve" }]
            })
        );
        assert_eq!(folder.files(), ["accounts.json"]);
    }

    #[test]
    fn treats_a_selection_that_is_not_listed_or_not_valid_as_damage() {
        for content in [
            r#"{"schema_version":1,"selected":"Alex","accounts":[{"type":"offline","name":"Steve"}]}"#,
            r#"{"schema_version":1,"selected":"no","accounts":[{"type":"offline","name":"no"}]}"#,
            r#"{"schema_version":1,"selected":"Steve","accounts":[{"type":"microsoft","name":"Steve"}]}"#,
            r#"{"selected":"Steve","accounts":[]}"#,
        ] {
            let folder = TempDir::new();
            plant(folder.path(), content);

            let result = JsonAccountStore::new(folder.path()).load();

            assert_eq!(result, Err(AccountStoreError::Corrupt), "{content}");
        }
    }

    #[test]
    fn reads_a_file_with_nothing_selected() {
        let folder = TempDir::new();
        plant(
            folder.path(),
            r#"{"schema_version":1,"selected":null,"accounts":[]}"#,
        );

        assert_eq!(JsonAccountStore::new(folder.path()).load(), Ok(None));
    }
}
