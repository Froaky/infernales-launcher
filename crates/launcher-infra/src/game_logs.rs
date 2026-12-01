//! The log files of the game on disk: `<data>/instances/<id>/logs/infernales-<date>.log`.
//!
//! A file is created per play and written line by line. Creating one also removes the oldest
//! files of the instance, keeping the newest [`KEPT_LOG_FILES`]; only names the launcher itself
//! writes are ever removed.

use std::fs::{File, OpenOptions};
use std::io::{LineWriter, Write};
use std::path::{Path, PathBuf};

use launcher_app::ports::{GameLogStore, LogStoreError, LogWriter};
use launcher_domain::game_log_file::{
    KEPT_LOG_FILES, files_to_delete, is_log_file_name, log_file_name,
};
use launcher_domain::install::layout;
use launcher_domain::instance::{InstanceId, Timestamp};

use crate::files::resolve;

/// How many files of the same second are tried before giving up.
const MAX_REPEATS: u32 = 1000;

/// [`GameLogStore`] over a folder of the local disk.
#[derive(Debug, Clone)]
pub struct FileGameLogStore {
    root: PathBuf,
}

impl FileGameLogStore {
    /// A store under the data folder `root`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn folder(&self, instance: &InstanceId) -> Result<PathBuf, LogStoreError> {
        let relative = layout::instance_logs(instance.as_str()).map_err(|_| LogStoreError)?;
        Ok(resolve(&self.root, &relative))
    }
}

impl GameLogStore for FileGameLogStore {
    fn create(
        &self,
        instance: &InstanceId,
        started: Timestamp,
    ) -> Result<Box<dyn LogWriter>, LogStoreError> {
        let folder = self.folder(instance)?;
        std::fs::create_dir_all(&folder).map_err(|_| LogStoreError)?;
        let file = create_new_file(&folder, started)?;
        remove_expired(&folder);
        Ok(Box::new(FileWriter(LineWriter::new(file))))
    }
}

/// Creates the file of a play. `create_new` fails when the name exists, so two plays that
/// start in the same second never write to the same file.
fn create_new_file(folder: &Path, started: Timestamp) -> Result<File, LogStoreError> {
    for repeat in 0..MAX_REPEATS {
        let path = folder.join(log_file_name(started, repeat));
        match OpenOptions::new().write(true).create_new(true).open(path) {
            Ok(file) => return Ok(file),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(_) => return Err(LogStoreError),
        }
    }
    Err(LogStoreError)
}

/// Removes the oldest log files. A file that cannot be removed (it is open in an editor, for
/// example) stays: rotation is housekeeping and must not stop a play.
fn remove_expired(folder: &Path) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    let names: Vec<String> = entries
        .filter_map(Result::ok)
        // `file_type` does not follow links, so a link named like a log is left alone.
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| is_log_file_name(name))
        .collect();
    for doomed in files_to_delete(&names, KEPT_LOG_FILES) {
        let _ = std::fs::remove_file(folder.join(doomed));
    }
}

/// A file written one line at a time. The line writer hands every line to the system as soon
/// as it is complete, so a crash of the game or of the launcher loses nothing already shown.
struct FileWriter(LineWriter<File>);

impl LogWriter for FileWriter {
    fn write_line(&mut self, line: &str) -> Result<(), LogStoreError> {
        // A line break inside a line would make one line look like two in the file.
        let single_line = line.replace(['\r', '\n'], " ");
        writeln!(self.0, "{single_line}").map_err(|_| LogStoreError)
    }
}

#[cfg(test)]
mod tests {
    use launcher_app::testing::{LogSubject, check_game_log_store_contract};

    use super::*;
    use crate::testing::TempDir;

    fn read_files(root: &Path, instance: &InstanceId) -> Vec<(String, Vec<String>)> {
        let folder = root.join("instances").join(instance.as_str()).join("logs");
        let Ok(entries) = std::fs::read_dir(folder) else {
            return Vec::new();
        };
        entries
            .map(|entry| {
                let path = entry.unwrap().path();
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                let text = std::fs::read_to_string(&path).unwrap();
                (name, text.lines().map(str::to_owned).collect())
            })
            .collect()
    }

    #[test]
    fn honours_the_game_log_store_contract() {
        check_game_log_store_contract(|| {
            let folder = TempDir::new();
            let root = folder.path().to_path_buf();
            LogSubject {
                store: FileGameLogStore::new(&root),
                read: move |instance: &InstanceId| read_files(&root, instance),
                keep_alive: folder,
            }
        });
    }

    #[test]
    fn rotation_never_removes_what_is_not_a_log_of_the_launcher() {
        let folder = TempDir::new();
        let id = InstanceId::from_bits(1);
        let logs = folder.path().join("instances/0000000000000001/logs");
        std::fs::create_dir_all(&logs).unwrap();
        for kept in ["latest.log", "notes.txt", "infernales-old.log"] {
            std::fs::write(logs.join(kept), "mine").unwrap();
        }
        let store = FileGameLogStore::new(folder.path());

        for second in 0..15 {
            store
                .create(&id, Timestamp::from_unix_seconds(1_764_600_000 + second))
                .unwrap();
        }

        let files = folder.files();
        for kept in ["latest.log", "notes.txt", "infernales-old.log"] {
            assert!(
                files.iter().any(|file| file.ends_with(kept)),
                "{kept} in {files:?}"
            );
        }
        let ours = files
            .iter()
            .filter(|file| file.contains("infernales-2025"))
            .count();
        assert_eq!(ours, KEPT_LOG_FILES);
    }

    #[test]
    fn a_line_break_inside_a_line_does_not_split_it() {
        let folder = TempDir::new();
        let id = InstanceId::from_bits(1);
        let store = FileGameLogStore::new(folder.path());
        let mut writer = store.create(&id, Timestamp::from_unix_seconds(0)).unwrap();

        writer.write_line("one\r\ntwo").unwrap();
        drop(writer);

        let files = read_files(folder.path(), &id);
        assert_eq!(files[0].1, ["one  two"]);
    }

    #[test]
    fn refuses_to_create_a_file_when_the_logs_folder_cannot_exist() {
        let folder = TempDir::new();
        // A file where the `instances` folder should be.
        std::fs::write(folder.path().join("instances"), "not a folder").unwrap();
        let store = FileGameLogStore::new(folder.path());

        let result = store.create(&InstanceId::from_bits(1), Timestamp::from_unix_seconds(0));

        assert!(result.is_err());
    }
}
