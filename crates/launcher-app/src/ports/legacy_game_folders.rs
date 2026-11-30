//! Port: game folders left by the first `play` command, before instances existed.

use launcher_domain::instance::InstanceId;

use super::InstanceStoreError;

/// The first `play` command of the CLI kept each version's game in `instances/<version>/game`.
/// An instance created for that version adopts the folder, worlds included.
pub trait LegacyGameFolders: Sync {
    /// Moves `instances/<legacy_name>/game` into the game folder of the instance `id`, which
    /// must not have one yet. Returns whether there was a folder to move. A `legacy_name`
    /// that is an instance identifier is never touched.
    ///
    /// # Errors
    /// Returns [`InstanceStoreError::Storage`] when the folder cannot be moved.
    fn adopt(&self, legacy_name: &str, id: &InstanceId) -> Result<bool, InstanceStoreError>;
}

impl<L: LegacyGameFolders + ?Sized> LegacyGameFolders for &L {
    fn adopt(&self, legacy_name: &str, id: &InstanceId) -> Result<bool, InstanceStoreError> {
        (**self).adopt(legacy_name, id)
    }
}
