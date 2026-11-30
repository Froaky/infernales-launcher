//! Port: unpacking native libraries for a launch.

use launcher_domain::launch::NativeArchive;
use launcher_domain::relative_path::RelativePath;

/// Unpacks native jars into the natives folder of a version.
pub trait NativesExtractor: Sync {
    /// Leaves `destination` (relative to the data folder) holding exactly the files of
    /// `archives`, minus their excluded entries. With no archives it is an empty folder.
    ///
    /// # Errors
    /// Returns a [`NativesError`]; on error `destination` is left as it was.
    fn extract(
        &self,
        archives: &[NativeArchive],
        destination: &RelativePath,
    ) -> Result<(), NativesError>;
}

impl<N: NativesExtractor + ?Sized> NativesExtractor for &N {
    fn extract(
        &self,
        archives: &[NativeArchive],
        destination: &RelativePath,
    ) -> Result<(), NativesError> {
        (**self).extract(archives, destination)
    }
}

/// Why the natives could not be unpacked.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum NativesError {
    /// The jar is missing or is not a valid archive.
    #[error("the native archive {archive} could not be read")]
    Unreadable {
        /// The jar.
        archive: RelativePath,
    },
    /// An entry would be written outside the natives folder, or is a link.
    #[error("the native archive {archive} has an unsafe entry {entry}")]
    UnsafeEntry {
        /// The jar.
        archive: RelativePath,
        /// The refused entry name.
        entry: String,
    },
    /// The unpacked content is larger than any real native library.
    #[error("the native archive {archive} unpacks to more than allowed")]
    TooLarge {
        /// The jar.
        archive: RelativePath,
    },
    /// The natives folder could not be written.
    #[error("the natives folder could not be written")]
    Storage,
}
