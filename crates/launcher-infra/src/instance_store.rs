//! Instances on disk: `<data>/instances/<id>/instance.json`.
//!
//! Format, version 3 (`docs/ARQUITECTURA.md`, section 14):
//!
//! ```json
//! {
//!   "schema_version": 3,
//!   "id": "3f9a0c1d2e4b5a69",
//!   "name": "Survival",
//!   "minecraft_version": "1.20.1",
//!   "loader": { "type": "vanilla" },
//!   "memory_mb": { "max": 2048 },
//!   "jvm_arguments": ["-XX:+UseG1GC"],
//!   "display": { "mode": "window", "width": 1280, "height": 720 },
//!   "created_at": 1764500000,
//!   "last_played": null
//! }
//! ```
//!
//! `display` is `{ "mode": "game_default" }`, `{ "mode": "window", "width": …, "height": … }`
//! or `{ "mode": "fullscreen" }`. Version 1 had neither `jvm_arguments` nor `display`: the
//! migration adds the defaults, so older instances load unchanged.
//!
//! `loader` is `{ "type": "vanilla" }` or `{ "type": "fabric", "version": "0.16.10" }`. Version 3
//! added the second one; version 2 files only ever held the first, so their migration changes
//! nothing but the version number, which keeps an older launcher from reading (and saving over)
//! an instance it cannot play.
//!
//! Dates are seconds since the Unix epoch. Unknown fields are ignored, so a newer launcher of
//! the same version can add optional ones.

use std::io;
use std::path::{Path, PathBuf};

use launcher_app::ports::{
    InstanceEntry, InstanceRepository, InstanceStoreError, LegacyGameFolders,
};
use launcher_domain::install::layout;
use launcher_domain::instance::{Instance, InstanceId, InstanceName, Loader, Timestamp};
use launcher_domain::launch::{DisplayMode, JvmArguments, Memory, Resolution};
use launcher_domain::loader::LoaderVersion;
use launcher_domain::version::VersionId;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::files::resolve;
use crate::versioned_json::{DocumentError, Migration, read_document, write_atomically};

/// Current version of `instance.json`.
pub const INSTANCE_SCHEMA_VERSION: u32 = 3;
/// Migrations of `instance.json`: entry `k` turns version `k + 1` into `k + 2`.
const MIGRATIONS: [Migration; 2] = [add_play_settings, allow_loaders];
/// Suffix of a folder being deleted; it is not an identifier, so listing ignores it.
const DELETING_SUFFIX: &str = ".deleting";

/// Version 1 had no extra JVM arguments and no window choice: the game's own behaviour.
fn add_play_settings(mut document: Value) -> Value {
    if let Some(object) = document.as_object_mut() {
        object.entry("jvm_arguments").or_insert_with(|| json!([]));
        object
            .entry("display")
            .or_insert_with(|| json!({ "mode": "game_default" }));
    }
    document
}

/// Version 3 added the Fabric loader. Every older `loader` is still valid as it is.
fn allow_loaders(document: Value) -> Value {
    document
}

#[derive(Debug, Serialize, Deserialize)]
struct InstanceFile {
    schema_version: u32,
    id: String,
    name: String,
    minecraft_version: String,
    loader: LoaderFile,
    memory_mb: MemoryFile,
    jvm_arguments: Vec<String>,
    display: DisplayFile,
    created_at: u64,
    last_played: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum LoaderFile {
    Vanilla,
    Fabric { version: String },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
enum DisplayFile {
    GameDefault,
    Window { width: u32, height: u32 },
    Fullscreen,
}

#[derive(Debug, Serialize, Deserialize)]
struct MemoryFile {
    max: u32,
}

impl From<&Instance> for InstanceFile {
    fn from(instance: &Instance) -> Self {
        Self {
            schema_version: INSTANCE_SCHEMA_VERSION,
            id: instance.id.to_string(),
            name: instance.name.as_str().to_owned(),
            minecraft_version: instance.version.as_str().to_owned(),
            loader: match &instance.loader {
                Loader::Vanilla => LoaderFile::Vanilla,
                Loader::Fabric { loader_version } => LoaderFile::Fabric {
                    version: loader_version.as_str().to_owned(),
                },
            },
            memory_mb: MemoryFile {
                max: instance.memory.maximum_mb(),
            },
            jvm_arguments: instance.jvm_arguments.as_slice().to_vec(),
            display: match instance.display {
                DisplayMode::GameDefault => DisplayFile::GameDefault,
                DisplayMode::Window(window) => DisplayFile::Window {
                    width: window.width(),
                    height: window.height(),
                },
                DisplayMode::Fullscreen => DisplayFile::Fullscreen,
            },
            created_at: instance.created_at.unix_seconds(),
            last_played: instance.last_played.map(Timestamp::unix_seconds),
        }
    }
}

impl InstanceFile {
    /// The instance it describes, when every field is valid and the id matches its folder.
    fn into_instance(self, folder: &InstanceId) -> Option<Instance> {
        let id = InstanceId::parse(&self.id).ok().filter(|id| id == folder)?;
        Some(Instance {
            id,
            name: InstanceName::parse(&self.name).ok()?,
            version: VersionId::parse(&self.minecraft_version).ok()?,
            loader: match self.loader {
                LoaderFile::Vanilla => Loader::Vanilla,
                LoaderFile::Fabric { version } => Loader::Fabric {
                    loader_version: LoaderVersion::parse(&version).ok()?,
                },
            },
            memory: Memory::with_maximum(self.memory_mb.max).ok()?,
            jvm_arguments: JvmArguments::parse(&self.jvm_arguments).ok()?,
            display: match self.display {
                DisplayFile::GameDefault => DisplayMode::GameDefault,
                DisplayFile::Window { width, height } => {
                    DisplayMode::Window(Resolution::new(width, height).ok()?)
                }
                DisplayFile::Fullscreen => DisplayMode::Fullscreen,
            },
            created_at: Timestamp::from_unix_seconds(self.created_at),
            last_played: self.last_played.map(Timestamp::from_unix_seconds),
        })
    }
}

/// The [`InstanceRepository`] of the data folder.
#[derive(Debug, Clone)]
pub struct JsonInstanceRepository {
    root: PathBuf,
}

impl JsonInstanceRepository {
    /// Instances under `root/instances`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn folder(&self, id: &InstanceId) -> Result<PathBuf, InstanceStoreError> {
        let relative =
            layout::instance_folder(id.as_str()).map_err(|_| InstanceStoreError::Corrupt)?;
        Ok(resolve(&self.root, &relative))
    }

    fn file(&self, id: &InstanceId) -> Result<PathBuf, InstanceStoreError> {
        let relative =
            layout::instance_file(id.as_str()).map_err(|_| InstanceStoreError::Corrupt)?;
        Ok(resolve(&self.root, &relative))
    }

    fn instances_root(&self) -> Result<PathBuf, InstanceStoreError> {
        let relative = layout::instances_root().map_err(|_| InstanceStoreError::Storage)?;
        Ok(resolve(&self.root, &relative))
    }

    fn entry(&self, id: InstanceId) -> Result<InstanceEntry, InstanceStoreError> {
        match self.get(&id) {
            Ok(instance) => Ok(InstanceEntry::Readable(instance)),
            Err(InstanceStoreError::Storage) => Err(InstanceStoreError::Storage),
            // A folder without its description is damaged, not absent.
            Err(InstanceStoreError::NotFound) => Ok(InstanceEntry::Broken {
                id,
                problem: InstanceStoreError::Corrupt,
            }),
            Err(problem) => Ok(InstanceEntry::Broken { id, problem }),
        }
    }
}

impl InstanceRepository for JsonInstanceRepository {
    fn list(&self) -> Result<Vec<InstanceEntry>, InstanceStoreError> {
        let folders = match std::fs::read_dir(self.instances_root()?) {
            Ok(folders) => folders,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err(InstanceStoreError::Storage),
        };
        let mut entries = Vec::new();
        for folder in folders {
            let folder = folder.map_err(|_| InstanceStoreError::Storage)?;
            let is_folder = folder.file_type().is_ok_and(|kind| kind.is_dir());
            let id = folder
                .file_name()
                .to_str()
                .and_then(|name| InstanceId::parse(name).ok());
            if let (true, Some(id)) = (is_folder, id) {
                entries.push(self.entry(id)?);
            }
        }
        Ok(entries)
    }

    fn get(&self, id: &InstanceId) -> Result<Instance, InstanceStoreError> {
        let file = self.file(id)?;
        let document = read_document(&file, INSTANCE_SCHEMA_VERSION, &MIGRATIONS).map_err(
            |error| match error {
                DocumentError::Missing => self.missing_file_error(id),
                DocumentError::Corrupt => InstanceStoreError::Corrupt,
                DocumentError::Newer { version } => {
                    InstanceStoreError::UnsupportedSchema { version }
                }
                DocumentError::Storage => InstanceStoreError::Storage,
            },
        )?;
        let description: InstanceFile =
            serde_json::from_value(document).map_err(|_| InstanceStoreError::Corrupt)?;
        description
            .into_instance(id)
            .ok_or(InstanceStoreError::Corrupt)
    }

    fn save(&self, instance: &Instance) -> Result<(), InstanceStoreError> {
        let file = self.file(&instance.id)?;
        let bytes = serde_json::to_vec_pretty(&InstanceFile::from(instance))
            .map_err(|_| InstanceStoreError::Storage)?;
        std::fs::create_dir_all(self.folder(&instance.id)?)
            .and_then(|()| write_atomically(&file, &bytes))
            .map_err(|_| InstanceStoreError::Storage)
    }

    fn delete(&self, id: &InstanceId) -> Result<(), InstanceStoreError> {
        let folder = self.folder(id)?;
        if !folder.is_dir() {
            return Err(InstanceStoreError::NotFound);
        }
        delete_folder(&folder).map_err(|_| InstanceStoreError::Storage)
    }
}

impl JsonInstanceRepository {
    /// No description: absent if the folder is absent too, damaged otherwise.
    fn missing_file_error(&self, id: &InstanceId) -> InstanceStoreError {
        match self.folder(id) {
            Ok(folder) if folder.is_dir() => InstanceStoreError::Corrupt,
            _ => InstanceStoreError::NotFound,
        }
    }
}

impl LegacyGameFolders for JsonInstanceRepository {
    fn adopt(&self, legacy_name: &str, id: &InstanceId) -> Result<bool, InstanceStoreError> {
        if InstanceId::parse(legacy_name).is_ok() {
            return Ok(false);
        }
        let Ok(legacy) = layout::instance_game(legacy_name) else {
            return Ok(false);
        };
        let legacy = resolve(&self.root, &legacy);
        let relative =
            layout::instance_game(id.as_str()).map_err(|_| InstanceStoreError::Corrupt)?;
        let adopted = resolve(&self.root, &relative);
        if !legacy.is_dir() || adopted.exists() {
            return Ok(false);
        }
        std::fs::create_dir_all(self.folder(id)?)
            .and_then(|()| std::fs::rename(&legacy, &adopted))
            .map_err(|_| InstanceStoreError::Storage)?;
        // The emptied version folder only held the game folder; a leftover is harmless.
        if let Some(parent) = legacy.parent() {
            let _ = std::fs::remove_dir(parent);
        }
        Ok(true)
    }
}

/// Renames the folder out of the list first, so the instance disappears at once or not at
/// all (Windows refuses the rename while the game holds a file open), then removes it. If
/// the removal fails halfway, the folder goes back to its place, damaged but listed, so the
/// player can try again.
fn delete_folder(folder: &Path) -> io::Result<()> {
    let mut doomed = folder.as_os_str().to_owned();
    doomed.push(DELETING_SUFFIX);
    let doomed = PathBuf::from(doomed);
    std::fs::rename(folder, &doomed)?;
    std::fs::remove_dir_all(&doomed).inspect_err(|_| {
        let _ = std::fs::rename(&doomed, folder);
    })
}

#[cfg(test)]
#[path = "instance_store_tests.rs"]
mod tests;
