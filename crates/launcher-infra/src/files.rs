//! The data folder on the local disk.
//!
//! Plain `std::fs` is used on purpose, also from `async` code: the operations are a metadata
//! lookup or a sequential read with a fixed buffer, which take microseconds on a local disk,
//! and avoiding `tokio::fs` saves a thread hop per call and a dependency feature.

use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

use launcher_app::ports::{FileCopier, InstalledFiles, RuntimeFiles, StorageError};
use launcher_domain::integrity::Sha1Hex;
use launcher_domain::java_runtime::RuntimeLink;
use launcher_domain::relative_path::RelativePath;

use crate::hash::sha1_of_reader;

/// The place of `path` under `root`. `path` is sanitised, so the result stays under `root`.
#[must_use]
pub fn resolve(root: &Path, path: &RelativePath) -> PathBuf {
    path.as_str()
        .split('/')
        .fold(root.to_path_buf(), |resolved, segment| {
            resolved.join(segment)
        })
}

/// [`InstalledFiles`] over a folder of the local disk.
#[derive(Debug, Clone)]
pub struct LocalFiles {
    root: PathBuf,
}

impl LocalFiles {
    /// Reads files under `root`, the data folder.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn size(&self, path: &RelativePath) -> Result<Option<u64>, StorageError> {
        match std::fs::metadata(resolve(&self.root, path)) {
            Ok(metadata) if metadata.is_file() => Ok(Some(metadata.len())),
            Ok(_) => Ok(None),
            Err(error) => missing_as_none(&error),
        }
    }

    fn digest(&self, path: &RelativePath) -> Result<Option<Sha1Hex>, StorageError> {
        let file = match File::open(resolve(&self.root, path)) {
            Ok(file) => file,
            Err(error) => return missing_as_none(&error),
        };
        sha1_of_reader(file).map(Some).map_err(|_| StorageError)
    }
}

fn missing_as_none<T>(error: &io::Error) -> Result<Option<T>, StorageError> {
    if error.kind() == io::ErrorKind::NotFound {
        Ok(None)
    } else {
        Err(StorageError)
    }
}

impl InstalledFiles for LocalFiles {
    fn size_of(
        &self,
        path: &RelativePath,
    ) -> impl Future<Output = Result<Option<u64>, StorageError>> + Send {
        std::future::ready(self.size(path))
    }

    fn sha1_of(
        &self,
        path: &RelativePath,
    ) -> impl Future<Output = Result<Option<Sha1Hex>, StorageError>> + Send {
        std::future::ready(self.digest(path))
    }
}

impl RuntimeFiles for LocalFiles {
    fn create_directory(&self, path: &RelativePath) -> Result<(), StorageError> {
        std::fs::create_dir_all(resolve(&self.root, path)).map_err(|_| StorageError)
    }

    fn mark_executable(&self, path: &RelativePath) -> Result<(), StorageError> {
        make_executable(&resolve(&self.root, path)).map_err(|_| StorageError)
    }

    fn create_link(&self, link: &RuntimeLink) -> Result<(), StorageError> {
        let path = resolve(&self.root, &link.path);
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(|_| StorageError)?;
        }
        match std::fs::remove_file(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(_) => return Err(StorageError),
        }
        place_link(&path, link, &self.root).map_err(|_| StorageError)
    }
}

impl FileCopier for LocalFiles {
    fn copy(&self, from: &RelativePath, to: &RelativePath) -> Result<(), StorageError> {
        let destination = resolve(&self.root, to);
        if let Some(folder) = destination.parent() {
            std::fs::create_dir_all(folder).map_err(|_| StorageError)?;
        }
        std::fs::copy(resolve(&self.root, from), destination)
            .map(|_| ())
            .map_err(|_| StorageError)
    }
}

/// Adds the execute permission wherever the read permission is set.
#[cfg(unix)]
fn make_executable(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    const READ_BITS: u32 = 0o444;
    let mut permissions = std::fs::metadata(path)?.permissions();
    let mode = permissions.mode();
    permissions.set_mode(mode | ((mode & READ_BITS) >> 2));
    std::fs::set_permissions(path, permissions)
}

/// Windows has no execute permission: the file only needs to exist.
#[cfg(not(unix))]
fn make_executable(path: &Path) -> io::Result<()> {
    std::fs::metadata(path).map(|_| ())
}

/// A relative symbolic link, exactly as the manifest writes it.
#[cfg(unix)]
fn place_link(path: &Path, link: &RuntimeLink, _root: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(&link.target, path)
}

/// Symbolic links need special rights on Windows, so the target is copied instead.
#[cfg(not(unix))]
fn place_link(path: &Path, link: &RuntimeLink, root: &Path) -> io::Result<()> {
    std::fs::copy(resolve(root, &link.resolved), path).map(|_| ())
}

#[cfg(test)]
mod tests {
    use launcher_app::ports::Sha1Hasher;

    use super::*;
    use crate::hash::RustCryptoSha1;
    use crate::testing::TempDir;

    fn path(raw: &str) -> RelativePath {
        RelativePath::parse(raw).unwrap()
    }

    #[tokio::test]
    async fn reads_the_size_and_hash_of_a_file() {
        let dir = TempDir::new();
        std::fs::create_dir_all(dir.path().join("a")).unwrap();
        std::fs::write(dir.path().join("a").join("b.jar"), b"content").unwrap();
        let files = LocalFiles::new(dir.path());

        assert_eq!(files.size_of(&path("a/b.jar")).await, Ok(Some(7)));
        assert_eq!(
            files.sha1_of(&path("a/b.jar")).await,
            Ok(Some(RustCryptoSha1.sha1(b"content")))
        );
    }

    #[tokio::test]
    async fn reports_a_missing_file_or_a_folder_as_absent() {
        let dir = TempDir::new();
        std::fs::create_dir_all(dir.path().join("a")).unwrap();
        let files = LocalFiles::new(dir.path());

        assert_eq!(files.size_of(&path("a/missing.jar")).await, Ok(None));
        assert_eq!(files.sha1_of(&path("x/missing.jar")).await, Ok(None));
        assert_eq!(files.size_of(&path("a")).await, Ok(None));
    }

    fn link() -> RuntimeLink {
        RuntimeLink {
            path: path("rt/legal/compiler/LICENSE"),
            target: "../base/LICENSE".to_owned(),
            resolved: path("rt/legal/base/LICENSE"),
        }
    }

    #[test]
    fn creates_folders_and_links_that_read_as_their_target() {
        let dir = TempDir::new();
        let files = LocalFiles::new(dir.path());
        files.create_directory(&path("rt/legal/base")).unwrap();
        std::fs::write(dir.path().join("rt/legal/base/LICENSE"), b"license").unwrap();

        files.create_link(&link()).unwrap();
        files.create_link(&link()).unwrap();

        let linked = std::fs::read(dir.path().join("rt/legal/compiler/LICENSE")).unwrap();
        assert_eq!(linked, b"license");
    }

    #[test]
    fn marks_an_existing_file_executable() {
        let dir = TempDir::new();
        let files = LocalFiles::new(dir.path());
        files.create_directory(&path("rt/bin")).unwrap();
        std::fs::write(dir.path().join("rt/bin/java"), b"program").unwrap();

        files.mark_executable(&path("rt/bin/java")).unwrap();

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let metadata = std::fs::metadata(dir.path().join("rt/bin/java")).unwrap();
            assert_eq!(metadata.permissions().mode() & 0o100, 0o100);
        }
        assert_eq!(
            files.mark_executable(&path("rt/bin/missing")),
            Err(StorageError)
        );
    }

    #[test]
    fn copies_a_file_into_new_folders() {
        let dir = TempDir::new();
        let files = LocalFiles::new(dir.path());
        std::fs::create_dir_all(dir.path().join("objects/bd")).unwrap();
        std::fs::write(dir.path().join("objects/bd/bdf4"), b"sound").unwrap();

        files
            .copy(
                &path("objects/bd/bdf4"),
                &path("virtual/legacy/sounds/a.ogg"),
            )
            .unwrap();

        let copy = std::fs::read(dir.path().join("virtual/legacy/sounds/a.ogg")).unwrap();
        assert_eq!(copy, b"sound");
        assert_eq!(
            files.copy(&path("objects/missing"), &path("x")),
            Err(StorageError)
        );
    }

    #[test]
    fn resolves_every_segment_under_the_root() {
        let resolved = resolve(Path::new("root"), &path("shared/libraries/a.jar"));
        assert_eq!(
            resolved,
            Path::new("root")
                .join("shared")
                .join("libraries")
                .join("a.jar")
        );
    }
}
