//! Showing a folder in the file manager of the system.
//!
//! The manager is started as a program with the folder as its only argument (never through a
//! shell), and only for a folder inside the data folder: the port takes a
//! [`RelativePath`](launcher_domain::relative_path::RelativePath), which cannot leave it.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use launcher_app::ports::{FolderOpenError, FolderOpener};
use launcher_domain::relative_path::RelativePath;

use crate::files::resolve;

/// [`FolderOpener`] over the file manager of the system.
#[derive(Debug, Clone)]
pub struct SystemFolderOpener {
    root: PathBuf,
}

impl SystemFolderOpener {
    /// An opener for folders under the data folder `root`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
}

impl FolderOpener for SystemFolderOpener {
    fn open(&self, folder: &RelativePath) -> Result<(), FolderOpenError> {
        let path = resolve(&self.root, folder);
        std::fs::create_dir_all(&path).map_err(|_| FolderOpenError::Storage)?;
        let absolute = std::path::absolute(&path).map_err(|_| FolderOpenError::Storage)?;
        let os = std::env::consts::OS;
        let mut manager = Command::new(file_manager(os))
            .arg(argument_for(os, &absolute))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| FolderOpenError::Unavailable)?;
        // Collected in the background so the finished manager does not stay as a zombie. Its
        // exit code means nothing: Explorer answers 1 even when it opened the folder.
        std::thread::spawn(move || {
            let _ = manager.wait();
        });
        Ok(())
    }
}

/// The program that shows a folder on `os`.
fn file_manager(os: &str) -> &'static str {
    match os {
        "windows" => "explorer.exe",
        "macos" => "open",
        _ => "xdg-open",
    }
}

/// The folder as the manager wants it: Explorer opens the user's documents instead of a path
/// that uses `/`, so the slashes of a data folder given with them are turned around.
fn argument_for(os: &str, path: &Path) -> OsString {
    if os == "windows" {
        OsString::from(path.to_string_lossy().replace('/', "\\"))
    } else {
        path.as_os_str().to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TempDir;

    #[test]
    fn picks_the_manager_of_each_system() {
        assert_eq!(file_manager("windows"), "explorer.exe");
        assert_eq!(file_manager("macos"), "open");
        assert_eq!(file_manager("linux"), "xdg-open");
        assert_eq!(file_manager("freebsd"), "xdg-open");
    }

    #[test]
    fn turns_the_slashes_around_for_explorer_only() {
        let path = Path::new("C:/data/instances/1/game");

        assert_eq!(
            argument_for("windows", path),
            OsString::from("C:\\data\\instances\\1\\game")
        );
        assert_eq!(argument_for("linux", path), path.as_os_str());
    }

    #[test]
    fn a_folder_that_cannot_exist_is_a_storage_error_and_starts_nothing() {
        let folder = TempDir::new();
        // A file where the `instances` folder should be.
        std::fs::write(folder.path().join("instances"), "not a folder").unwrap();
        let opener = SystemFolderOpener::new(folder.path());
        let wanted = RelativePath::parse("instances/0000000000000001/game").unwrap();

        assert_eq!(opener.open(&wanted), Err(FolderOpenError::Storage));
    }
}
