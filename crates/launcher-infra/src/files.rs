//! The data folder on the local disk.
//!
//! Plain `std::fs` is used on purpose, also from `async` code: the operations are a metadata
//! lookup or a sequential read with a fixed buffer, which take microseconds on a local disk,
//! and avoiding `tokio::fs` saves a thread hop per call and a dependency feature.

use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

use launcher_app::ports::{InstalledFiles, StorageError};
use launcher_domain::integrity::Sha1Hex;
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
