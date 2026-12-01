//! What Infernales installed in each instance: `<data>/instances/<id>/mods.json`.
//!
//! Format, version 1 (`docs/ARQUITECTURA.md`, section 17):
//!
//! ```json
//! {
//!   "schema_version": 1,
//!   "mods": [
//!     {
//!       "project": "YL57xq9U", "slug": "iris", "title": "Iris Shaders",
//!       "version": "s5eFLITc", "version_number": "1.7.6+1.20.1",
//!       "file_name": "iris-1.7.6+mc1.20.1.jar",
//!       "sha512": "f1337b04…", "size": 2726899,
//!       "reason": "chosen",
//!       "requires": ["AANobbMI"], "incompatible": []
//!     }
//!   ]
//! }
//! ```
//!
//! `reason` is `chosen` (the player asked for it) or `dependency` (another mod needs it).
//! One record that cannot be read makes the whole file damaged: the list says what is the
//! launcher's and what is the player's, so guessing would be worse than stopping. A file from
//! a newer launcher is never read or overwritten.

use std::path::PathBuf;

use launcher_app::ports::{InstanceModsStore, ModsStoreError};
use launcher_domain::install::layout;
use launcher_domain::instance::InstanceId;
use launcher_domain::integrity::Sha512Hex;
use launcher_domain::mods::{
    InstallReason, InstalledMod, InstalledMods, ModFileName, ModVersionId, ProjectId,
};
use serde::{Deserialize, Serialize};

use crate::files::resolve;
use crate::versioned_json::{DocumentError, Migration, read_document, write_atomically};

/// Current version of `mods.json`.
pub const MODS_SCHEMA_VERSION: u32 = 1;
/// Migrations of `mods.json`: there are none yet.
const MIGRATIONS: [Migration; 0] = [];

#[derive(Debug, Serialize, Deserialize)]
struct ModsFile {
    schema_version: u32,
    mods: Vec<ModRecord>,
}

#[derive(Debug, Serialize, Deserialize)]
struct ModRecord {
    project: String,
    slug: String,
    title: String,
    version: String,
    version_number: String,
    file_name: String,
    sha512: String,
    size: u64,
    reason: ReasonRecord,
    #[serde(default)]
    requires: Vec<String>,
    #[serde(default)]
    incompatible: Vec<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ReasonRecord {
    Chosen,
    Dependency,
}

impl From<&InstalledMod> for ModRecord {
    fn from(installed: &InstalledMod) -> Self {
        Self {
            project: installed.project.to_string(),
            slug: installed.slug.clone(),
            title: installed.title.clone(),
            version: installed.version.to_string(),
            version_number: installed.version_number.clone(),
            file_name: installed.file_name.to_string(),
            sha512: installed.sha512.to_string(),
            size: installed.size,
            reason: match installed.reason {
                InstallReason::Chosen => ReasonRecord::Chosen,
                InstallReason::Dependency => ReasonRecord::Dependency,
            },
            requires: installed.requires.iter().map(ToString::to_string).collect(),
            incompatible: installed
                .incompatible
                .iter()
                .map(ToString::to_string)
                .collect(),
        }
    }
}

impl ModRecord {
    /// The mod it describes, when every field is valid. The file name must already be in the
    /// safe form this launcher writes, so a hand-edited `mods.json` cannot name another path.
    fn into_installed(self) -> Option<InstalledMod> {
        let ids = |raw: &[String]| -> Option<Vec<ProjectId>> {
            raw.iter().map(|id| ProjectId::parse(id).ok()).collect()
        };
        Some(InstalledMod {
            requires: ids(&self.requires)?,
            incompatible: ids(&self.incompatible)?,
            project: ProjectId::parse(&self.project).ok()?,
            slug: self.slug,
            title: self.title,
            version: ModVersionId::parse(&self.version).ok()?,
            version_number: self.version_number,
            file_name: ModFileName::from_stored(&self.file_name).ok()?,
            sha512: Sha512Hex::parse(&self.sha512).ok()?,
            size: self.size,
            reason: match self.reason {
                ReasonRecord::Chosen => InstallReason::Chosen,
                ReasonRecord::Dependency => InstallReason::Dependency,
            },
        })
    }
}

/// The [`InstanceModsStore`] of the data folder.
#[derive(Debug, Clone)]
pub struct JsonModsStore {
    root: PathBuf,
}

impl JsonModsStore {
    /// Lists under `root`, the data folder.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn file(&self, instance: &InstanceId) -> Result<PathBuf, ModsStoreError> {
        let relative =
            layout::instance_mods_file(instance.as_str()).map_err(|_| ModsStoreError::Corrupt)?;
        Ok(resolve(&self.root, &relative))
    }

    /// The list of `instance`, or `None` when there is no file.
    fn read(&self, instance: &InstanceId) -> Result<Option<InstalledMods>, ModsStoreError> {
        let document = match read_document(&self.file(instance)?, MODS_SCHEMA_VERSION, &MIGRATIONS)
        {
            Ok(document) => document,
            Err(DocumentError::Missing) => return Ok(None),
            Err(DocumentError::Corrupt) => return Err(ModsStoreError::Corrupt),
            Err(DocumentError::Newer { version }) => {
                return Err(ModsStoreError::UnsupportedSchema { version });
            }
            Err(DocumentError::Storage) => return Err(ModsStoreError::Storage),
        };
        let file: ModsFile =
            serde_json::from_value(document).map_err(|_| ModsStoreError::Corrupt)?;
        let mods: Option<Vec<InstalledMod>> = file
            .mods
            .into_iter()
            .map(ModRecord::into_installed)
            .collect();
        mods.map(InstalledMods::new)
            .map(Some)
            .ok_or(ModsStoreError::Corrupt)
    }
}

impl InstanceModsStore for JsonModsStore {
    fn load(&self, instance: &InstanceId) -> Result<InstalledMods, ModsStoreError> {
        Ok(self.read(instance)?.unwrap_or_default())
    }

    fn save(&self, instance: &InstanceId, mods: &InstalledMods) -> Result<(), ModsStoreError> {
        // A list from a newer launcher, or a damaged one, is not replaced behind the player's
        // back: reading it first is what refuses.
        self.read(instance)?;
        let file = ModsFile {
            schema_version: MODS_SCHEMA_VERSION,
            mods: mods.all().iter().map(ModRecord::from).collect(),
        };
        let bytes = serde_json::to_vec_pretty(&file).map_err(|_| ModsStoreError::Storage)?;
        let path = self.file(instance)?;
        let folder = path.parent().ok_or(ModsStoreError::Storage)?;
        std::fs::create_dir_all(folder)
            .and_then(|()| write_atomically(&path, &bytes))
            .map_err(|_| ModsStoreError::Storage)
    }

    fn copy(&self, from: &InstanceId, to: &InstanceId) -> Result<(), ModsStoreError> {
        match self.read(from)? {
            Some(mods) => self.save(to, &mods),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
#[path = "mods_store_tests.rs"]
mod tests;
