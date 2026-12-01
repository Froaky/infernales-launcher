//! Copying the game folder of an instance on the local disk.
//!
//! The copy is built in `instances/<to>.copying/` and moved into place only when it is
//! complete, so a failure or a crash never leaves a half-copied game folder where the game
//! would use it. Symbolic links and junctions are never followed: they are left out, so a link
//! inside a game folder cannot make the copy read or write anywhere else.

use std::io;
use std::path::{Path, PathBuf};

use launcher_app::ports::{GameFolderCopier, InstanceStoreError};
use launcher_domain::install::layout;
use launcher_domain::instance::InstanceId;

use crate::files::resolve;

/// Suffix of the folder a copy is built in; it is not an identifier, so listing ignores it.
const COPYING_SUFFIX: &str = ".copying";
/// Deepest folder nesting copied. A game folder is a few levels deep; this only stops a loop
/// that something other than a link could cause.
const MAX_DEPTH: usize = 64;

/// [`GameFolderCopier`] over a folder of the local disk.
#[derive(Debug, Clone)]
pub struct LocalGameFolderCopier {
    root: PathBuf,
}

impl LocalGameFolderCopier {
    /// A copier under the data folder `root`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn instance_folder(&self, id: &InstanceId) -> Result<PathBuf, InstanceStoreError> {
        let relative =
            layout::instance_folder(id.as_str()).map_err(|_| InstanceStoreError::Corrupt)?;
        Ok(resolve(&self.root, &relative))
    }
}

impl GameFolderCopier for LocalGameFolderCopier {
    fn copy_game(&self, from: &InstanceId, to: &InstanceId) -> Result<(), InstanceStoreError> {
        let source = self.instance_folder(from)?.join("game");
        let destination_folder = self.instance_folder(to)?;
        let destination = destination_folder.join("game");
        if destination.exists() {
            return Err(InstanceStoreError::Storage);
        }
        // `symlink_metadata` does not follow a link standing in for the whole game folder.
        match std::fs::symlink_metadata(&source) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => return Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(_) => return Err(InstanceStoreError::Storage),
        }
        let mut building = destination_folder.clone().into_os_string();
        building.push(COPYING_SUFFIX);
        let building = PathBuf::from(building);
        let result = build_copy(&source, &building).and_then(|built| {
            std::fs::create_dir_all(&destination_folder)?;
            std::fs::rename(built, &destination)
        });
        // The folder is empty after the move; on failure it holds the partial copy.
        let _ = std::fs::remove_dir_all(&building);
        result.map_err(|_| InstanceStoreError::Storage)
    }
}

/// Copies `source` into `<building>/game` and returns that path.
fn build_copy(source: &Path, building: &Path) -> io::Result<PathBuf> {
    let _ = std::fs::remove_dir_all(building);
    let target = building.join("game");
    std::fs::create_dir_all(&target)?;
    copy_folder(source, &target, 0)?;
    Ok(target)
}

fn copy_folder(source: &Path, target: &Path, depth: usize) -> io::Result<()> {
    if depth > MAX_DEPTH {
        return Err(io::Error::other("the game folder is nested too deeply"));
    }
    for entry in std::fs::read_dir(source)? {
        let entry = entry?;
        // Not following links: a link reports itself, never what it points to.
        let kind = entry.file_type()?;
        let destination = target.join(entry.file_name());
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            std::fs::create_dir(&destination)?;
            copy_folder(&entry.path(), &destination, depth + 1)?;
        } else if kind.is_file() {
            std::fs::copy(entry.path(), destination)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TempDir;

    fn ids() -> (InstanceId, InstanceId) {
        (InstanceId::from_bits(1), InstanceId::from_bits(2))
    }

    fn plant_world(root: &Path) {
        let game = root.join("instances/0000000000000001/game");
        std::fs::create_dir_all(game.join("saves/World 1/region")).unwrap();
        std::fs::write(game.join("saves/World 1/level.dat"), "level").unwrap();
        std::fs::write(game.join("saves/World 1/region/r.0.0.mca"), "chunks").unwrap();
        std::fs::write(game.join("options.txt"), "fov:90").unwrap();
        std::fs::create_dir_all(game.join("empty")).unwrap();
        std::fs::write(root.join("instances/0000000000000001/instance.json"), "{}").unwrap();
        std::fs::create_dir_all(root.join("instances/0000000000000001/logs")).unwrap();
        std::fs::write(root.join("instances/0000000000000001/logs/a.log"), "log").unwrap();
    }

    #[test]
    fn copies_the_worlds_and_options_and_nothing_else() {
        let folder = TempDir::new();
        plant_world(folder.path());
        let (from, to) = ids();

        LocalGameFolderCopier::new(folder.path())
            .copy_game(&from, &to)
            .unwrap();

        let copied: Vec<String> = folder
            .files()
            .into_iter()
            .filter(|file| file.starts_with("instances/0000000000000002"))
            .collect();
        assert_eq!(
            copied,
            [
                "instances/0000000000000002/game/options.txt",
                "instances/0000000000000002/game/saves/World 1/level.dat",
                "instances/0000000000000002/game/saves/World 1/region/r.0.0.mca",
            ]
        );
        assert!(
            folder
                .path()
                .join("instances/0000000000000002/game/empty")
                .is_dir()
        );
        assert!(
            !folder
                .path()
                .join("instances/0000000000000002.copying")
                .exists()
        );
        assert_eq!(
            std::fs::read_to_string(
                folder
                    .path()
                    .join("instances/0000000000000002/game/options.txt")
            )
            .unwrap(),
            "fov:90"
        );
    }

    #[test]
    fn leaves_the_original_untouched() {
        let folder = TempDir::new();
        plant_world(folder.path());
        let (from, to) = ids();
        let before = folder.files();

        LocalGameFolderCopier::new(folder.path())
            .copy_game(&from, &to)
            .unwrap();

        let after: Vec<String> = folder
            .files()
            .into_iter()
            .filter(|file| file.starts_with("instances/0000000000000001"))
            .collect();
        assert_eq!(before, after);
    }

    #[test]
    fn copies_nothing_when_the_source_was_never_played() {
        let folder = TempDir::new();
        std::fs::create_dir_all(folder.path().join("instances/0000000000000001")).unwrap();
        let (from, to) = ids();

        let result = LocalGameFolderCopier::new(folder.path()).copy_game(&from, &to);

        assert_eq!(result, Ok(()));
        assert!(
            !folder
                .path()
                .join("instances/0000000000000002/game")
                .exists()
        );
    }

    #[test]
    fn refuses_to_replace_an_existing_game_folder() {
        let folder = TempDir::new();
        plant_world(folder.path());
        std::fs::create_dir_all(folder.path().join("instances/0000000000000002/game")).unwrap();
        let (from, to) = ids();

        let result = LocalGameFolderCopier::new(folder.path()).copy_game(&from, &to);

        assert_eq!(result, Err(InstanceStoreError::Storage));
    }

    #[test]
    fn leaves_nothing_behind_when_the_copy_fails() {
        let folder = TempDir::new();
        plant_world(folder.path());
        // A file where the destination instance folder should be makes the final move fail.
        std::fs::write(
            folder.path().join("instances/0000000000000002"),
            "in the way",
        )
        .unwrap();
        let (from, to) = ids();

        let result = LocalGameFolderCopier::new(folder.path()).copy_game(&from, &to);

        assert_eq!(result, Err(InstanceStoreError::Storage));
        assert!(
            !folder
                .path()
                .join("instances/0000000000000002.copying")
                .exists()
        );
    }

    #[test]
    fn does_not_follow_symbolic_links() {
        let folder = TempDir::new();
        plant_world(folder.path());
        let outside = TempDir::new();
        std::fs::write(outside.path().join("secret.txt"), "secret").unwrap();
        let game = folder.path().join("instances/0000000000000001/game");
        // Creating a link needs a privilege on Windows: without it there is nothing to check.
        let linked = symlink_dir(outside.path(), &game.join("link")).is_ok()
            & symlink_file(&outside.path().join("secret.txt"), &game.join("secret.txt")).is_ok();
        let (from, to) = ids();

        LocalGameFolderCopier::new(folder.path())
            .copy_game(&from, &to)
            .unwrap();

        let copy = folder.path().join("instances/0000000000000002/game");
        assert!(!copy.join("link").exists());
        assert!(!copy.join("secret.txt").exists());
        assert!(copy.join("options.txt").exists(), "linked: {linked}");
    }

    #[cfg(unix)]
    fn symlink_dir(target: &Path, link: &Path) -> io::Result<()> {
        std::os::unix::fs::symlink(target, link)
    }

    #[cfg(unix)]
    fn symlink_file(target: &Path, link: &Path) -> io::Result<()> {
        std::os::unix::fs::symlink(target, link)
    }

    #[cfg(windows)]
    fn symlink_dir(target: &Path, link: &Path) -> io::Result<()> {
        std::os::windows::fs::symlink_dir(target, link)
    }

    #[cfg(windows)]
    fn symlink_file(target: &Path, link: &Path) -> io::Result<()> {
        std::os::windows::fs::symlink_file(target, link)
    }
}
