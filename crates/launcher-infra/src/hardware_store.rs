//! The corrections the player made to the detected hardware: `<data>/hardware.json`.
//!
//! Format, version 1 (`docs/ARQUITECTURA.md`, section 18). Only the corrected parts are present:
//!
//! ```json
//! { "schema_version": 1, "memory_mb": 16384, "gpu_names": ["NVIDIA GeForce RTX 3060"],
//!   "disk": "ssd", "screen": { "width": 2560, "height": 1440 } }
//! ```
//!
//! `cpu_name`, `cpu_threads`, `memory_mb`, `disk` (`ssd` or `hdd`) and `screen` may be missing or
//! `null`; `gpu_names` may be missing or empty. A value that does not pass the same checks as
//! what the player types makes the file damaged. Unknown fields are ignored.

use std::path::PathBuf;

use launcher_app::ports::{HardwareCorrectionError, HardwareCorrectionStore};
use launcher_domain::hardware::{DiskKind, HardwareProfile, Screen};
use launcher_domain::install::layout;
use serde::{Deserialize, Serialize};

use crate::files::resolve;
use crate::versioned_json::{DocumentError, Migration, read_document, write_atomically};

/// Current version of `hardware.json`.
pub const HARDWARE_SCHEMA_VERSION: u32 = 1;
/// Migrations of `hardware.json`: there are none yet.
const MIGRATIONS: [Migration; 0] = [];

#[derive(Debug, Serialize, Deserialize)]
struct HardwareFile {
    schema_version: u32,
    #[serde(default)]
    cpu_name: Option<String>,
    #[serde(default)]
    cpu_threads: Option<u16>,
    #[serde(default)]
    memory_mb: Option<u32>,
    #[serde(default)]
    gpu_names: Vec<String>,
    #[serde(default)]
    disk: Option<String>,
    #[serde(default)]
    screen: Option<ScreenFile>,
}

#[derive(Debug, Serialize, Deserialize)]
struct ScreenFile {
    width: u32,
    height: u32,
}

impl HardwareFile {
    fn profile(self) -> Result<HardwareProfile, HardwareCorrectionError> {
        let disk = match self.disk.as_deref() {
            None => None,
            Some("ssd") => Some(DiskKind::Ssd),
            Some("hdd") => Some(DiskKind::Hdd),
            Some(_) => return Err(HardwareCorrectionError::Corrupt),
        };
        HardwareProfile {
            cpu_name: self.cpu_name,
            cpu_threads: self.cpu_threads,
            memory_mb: self.memory_mb,
            gpu_names: self.gpu_names,
            disk,
            screen: self.screen.map(|screen| Screen {
                width: screen.width,
                height: screen.height,
            }),
        }
        .checked()
        .map_err(|_| HardwareCorrectionError::Corrupt)
    }
}

impl From<&HardwareProfile> for HardwareFile {
    fn from(profile: &HardwareProfile) -> Self {
        Self {
            schema_version: HARDWARE_SCHEMA_VERSION,
            cpu_name: profile.cpu_name.clone(),
            cpu_threads: profile.cpu_threads,
            memory_mb: profile.memory_mb,
            gpu_names: profile.gpu_names.clone(),
            disk: profile.disk.map(|disk| match disk {
                DiskKind::Ssd => "ssd".to_owned(),
                DiskKind::Hdd => "hdd".to_owned(),
            }),
            screen: profile.screen.map(|screen| ScreenFile {
                width: screen.width,
                height: screen.height,
            }),
        }
    }
}

/// [`HardwareCorrectionStore`] over `<data>/hardware.json`.
#[derive(Debug, Clone)]
pub struct JsonHardwareCorrectionStore {
    root: PathBuf,
}

impl JsonHardwareCorrectionStore {
    /// A store under the data folder `root`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn path(&self) -> Result<PathBuf, HardwareCorrectionError> {
        let relative = layout::hardware_file().map_err(|_| HardwareCorrectionError::Storage)?;
        Ok(resolve(&self.root, &relative))
    }
}

impl HardwareCorrectionStore for JsonHardwareCorrectionStore {
    fn load(&self) -> Result<Option<HardwareProfile>, HardwareCorrectionError> {
        match read_document(&self.path()?, HARDWARE_SCHEMA_VERSION, &MIGRATIONS) {
            Ok(document) => serde_json::from_value::<HardwareFile>(document)
                .map_err(|_| HardwareCorrectionError::Corrupt)?
                .profile()
                .map(Some),
            Err(DocumentError::Missing) => Ok(None),
            Err(DocumentError::Corrupt) => Err(HardwareCorrectionError::Corrupt),
            Err(DocumentError::Newer { version }) => {
                Err(HardwareCorrectionError::UnsupportedSchema { version })
            }
            Err(DocumentError::Storage) => Err(HardwareCorrectionError::Storage),
        }
    }

    fn save(&self, correction: &HardwareProfile) -> Result<(), HardwareCorrectionError> {
        match self.load() {
            Err(newer @ HardwareCorrectionError::UnsupportedSchema { .. }) => return Err(newer),
            Err(HardwareCorrectionError::Storage) => return Err(HardwareCorrectionError::Storage),
            // A damaged file only held corrections the player can type again: saving replaces it.
            Ok(_) | Err(HardwareCorrectionError::Corrupt) => {}
        }
        let bytes = serde_json::to_vec_pretty(&HardwareFile::from(correction))
            .map_err(|_| HardwareCorrectionError::Storage)?;
        let path = self.path()?;
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(|_| HardwareCorrectionError::Storage)?;
        }
        write_atomically(&path, &bytes).map_err(|_| HardwareCorrectionError::Storage)
    }
}

#[cfg(test)]
mod tests {
    use launcher_app::testing::NEWER_SCHEMA;
    use launcher_app::testing::store_contract::{Damage, StoreSubject};
    use launcher_app::testing::tuning_contract::check_hardware_correction_store_contract;

    use super::*;
    use crate::testing::TempDir;

    fn plant(root: &std::path::Path, content: &str) {
        std::fs::write(root.join("hardware.json"), content).unwrap();
    }

    #[test]
    fn honours_the_correction_store_contract() {
        check_hardware_correction_store_contract(|| {
            let folder = TempDir::new();
            let root = folder.path().to_path_buf();
            StoreSubject {
                store: JsonHardwareCorrectionStore::new(&root),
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
        let store = JsonHardwareCorrectionStore::new(folder.path());

        store
            .save(&HardwareProfile {
                memory_mb: Some(16_384),
                gpu_names: vec!["NVIDIA GeForce RTX 3060".to_owned()],
                disk: Some(DiskKind::Ssd),
                ..HardwareProfile::default()
            })
            .unwrap();

        let text = std::fs::read_to_string(folder.path().join("hardware.json")).unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&text).unwrap(),
            serde_json::json!({
                "schema_version": 1, "cpu_name": null, "cpu_threads": null, "memory_mb": 16384,
                "gpu_names": ["NVIDIA GeForce RTX 3060"], "disk": "ssd", "screen": null
            })
        );
        assert_eq!(folder.files(), ["hardware.json"]);
    }

    #[test]
    fn reads_a_file_with_missing_and_unknown_fields() {
        let folder = TempDir::new();
        plant(
            folder.path(),
            r#"{"schema_version":1,"memory_mb":8192,"added_later":true}"#,
        );

        let loaded = JsonHardwareCorrectionStore::new(folder.path())
            .load()
            .unwrap();

        assert_eq!(
            loaded,
            Some(HardwareProfile {
                memory_mb: Some(8192),
                ..HardwareProfile::default()
            })
        );
    }

    #[test]
    fn treats_values_the_player_could_not_have_typed_as_damage() {
        for content in [
            r#"{"schema_version":1,"disk":"floppy"}"#,
            r#"{"schema_version":1,"cpu_threads":0}"#,
            r#"{"schema_version":1,"memory_mb":1}"#,
            r#"{"schema_version":1,"gpu_names":["a","b","c","d","e"]}"#,
            r#"{"schema_version":1,"memory_mb":"lots"}"#,
            r#"{"memory_mb":8192}"#,
        ] {
            let folder = TempDir::new();
            plant(folder.path(), content);

            let loaded = JsonHardwareCorrectionStore::new(folder.path()).load();

            assert_eq!(loaded, Err(HardwareCorrectionError::Corrupt), "{content}");
        }
    }
}
