//! Dated copies of `options.txt` and `instance.json`, taken before tuning changes them.
//!
//! Each copy is a folder `<data>/instances/<id>/tuning-backups/<seconds>/` with the two files,
//! byte for byte (`options.txt` is missing from the folder when the game had not written it).
//! The folder is built under a `.part` name and renamed when complete, so a crash never leaves a
//! copy that looks whole and is not. Restoring writes each file atomically; a copy that had no
//! `options.txt` removes the current one, so the instance goes back to exactly how it was.

use std::io::Read;
use std::path::{Path, PathBuf};

use launcher_app::ports::{TuningBackup, TuningBackupError, TuningBackups};
use launcher_domain::install::layout;
use launcher_domain::instance::{InstanceId, Timestamp};

use crate::files::resolve;
use crate::versioned_json::write_atomically;

const INSTANCE_FILE: &str = "instance.json";
const OPTIONS_FILE: &str = "options.txt";
const PART_SUFFIX: &str = ".part";
/// The files copied are a few kilobytes; a larger one is not what the launcher or the game wrote.
const MAX_COPIED_BYTES: u64 = 1024 * 1024;

/// [`TuningBackups`] over the instance folders of the data folder.
#[derive(Debug, Clone)]
pub struct FileTuningBackups {
    root: PathBuf,
}

impl FileTuningBackups {
    /// Copies under the data folder `root`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn folder(&self, instance: &InstanceId) -> Result<PathBuf, TuningBackupError> {
        let relative = layout::instance_tuning_backups(instance.as_str())
            .map_err(|_| TuningBackupError::Storage)?;
        Ok(resolve(&self.root, &relative))
    }

    fn instance_file(&self, instance: &InstanceId) -> Result<PathBuf, TuningBackupError> {
        let relative =
            layout::instance_file(instance.as_str()).map_err(|_| TuningBackupError::Storage)?;
        Ok(resolve(&self.root, &relative))
    }

    fn options_file(&self, instance: &InstanceId) -> Result<PathBuf, TuningBackupError> {
        let relative = layout::instance_options_file(instance.as_str())
            .map_err(|_| TuningBackupError::Storage)?;
        Ok(resolve(&self.root, &relative))
    }

    fn copy_folder(
        &self,
        instance: &InstanceId,
        backup: TuningBackup,
    ) -> Result<PathBuf, TuningBackupError> {
        Ok(self
            .folder(instance)?
            .join(backup.taken_at.unix_seconds().to_string()))
    }
}

impl TuningBackups for FileTuningBackups {
    fn create(
        &self,
        instance: &InstanceId,
        at: Timestamp,
    ) -> Result<TuningBackup, TuningBackupError> {
        let folder = self.folder(instance)?;
        std::fs::create_dir_all(&folder).map_err(|_| TuningBackupError::Storage)?;
        let mut taken_at = at;
        while folder.join(taken_at.unix_seconds().to_string()).exists() {
            taken_at = Timestamp::from_unix_seconds(taken_at.unix_seconds().saturating_add(1));
        }
        let finished = folder.join(taken_at.unix_seconds().to_string());
        let building = folder.join(format!("{}{PART_SUFFIX}", taken_at.unix_seconds()));
        let built = self.build(instance, &building).and_then(|()| {
            std::fs::rename(&building, &finished).map_err(|_| TuningBackupError::Storage)
        });
        if built.is_err() {
            let _ = std::fs::remove_dir_all(&building);
        }
        built.map(|()| TuningBackup { taken_at })
    }

    fn latest(&self, instance: &InstanceId) -> Result<Option<TuningBackup>, TuningBackupError> {
        let entries = match std::fs::read_dir(self.folder(instance)?) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(TuningBackupError::Storage),
        };
        let mut latest = None;
        for entry in entries {
            let name = entry.map_err(|_| TuningBackupError::Storage)?.file_name();
            // Folders still being built (`.part`) or foreign ones are not copies.
            let Some(seconds) = name.to_str().and_then(|name| name.parse::<u64>().ok()) else {
                continue;
            };
            latest = latest.max(Some(seconds));
        }
        Ok(latest.map(|seconds| TuningBackup {
            taken_at: Timestamp::from_unix_seconds(seconds),
        }))
    }

    fn restore(
        &self,
        instance: &InstanceId,
        backup: TuningBackup,
    ) -> Result<(), TuningBackupError> {
        let copy = self.copy_folder(instance, backup)?;
        let saved_instance =
            read_small(&copy.join(INSTANCE_FILE))?.ok_or(TuningBackupError::NotFound)?;
        let saved_options = read_small(&copy.join(OPTIONS_FILE))?;
        write_atomically(&self.instance_file(instance)?, &saved_instance)
            .map_err(|_| TuningBackupError::Storage)?;
        let options = self.options_file(instance)?;
        match saved_options {
            Some(bytes) => {
                if let Some(folder) = options.parent() {
                    std::fs::create_dir_all(folder).map_err(|_| TuningBackupError::Storage)?;
                }
                write_atomically(&options, &bytes).map_err(|_| TuningBackupError::Storage)
            }
            None => remove_if_present(&options),
        }
    }

    fn discard(
        &self,
        instance: &InstanceId,
        backup: TuningBackup,
    ) -> Result<(), TuningBackupError> {
        match std::fs::remove_dir_all(self.copy_folder(instance, backup)?) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(TuningBackupError::Storage),
        }
    }
}

impl FileTuningBackups {
    /// Fills `destination` with the files of `instance` as they are now.
    fn build(&self, instance: &InstanceId, destination: &Path) -> Result<(), TuningBackupError> {
        // A leftover of a crash with the same name: it is not complete, so it is not kept.
        let _ = std::fs::remove_dir_all(destination);
        std::fs::create_dir_all(destination).map_err(|_| TuningBackupError::Storage)?;
        let saved_instance =
            read_small(&self.instance_file(instance)?)?.ok_or(TuningBackupError::Storage)?;
        std::fs::write(destination.join(INSTANCE_FILE), saved_instance)
            .map_err(|_| TuningBackupError::Storage)?;
        if let Some(options) = read_small(&self.options_file(instance)?)? {
            std::fs::write(destination.join(OPTIONS_FILE), options)
                .map_err(|_| TuningBackupError::Storage)?;
        }
        Ok(())
    }
}

/// The bytes of `path`, `None` when there is no file.
fn read_small(path: &Path) -> Result<Option<Vec<u8>>, TuningBackupError> {
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(TuningBackupError::Storage),
    };
    let mut bytes = Vec::new();
    file.take(MAX_COPIED_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| TuningBackupError::Storage)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_COPIED_BYTES {
        return Err(TuningBackupError::Storage);
    }
    Ok(Some(bytes))
}

fn remove_if_present(path: &Path) -> Result<(), TuningBackupError> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(TuningBackupError::Storage),
    }
}

#[cfg(test)]
#[path = "tuning_backups_tests.rs"]
mod tests;
