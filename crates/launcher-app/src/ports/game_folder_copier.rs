//! Port: copying the game folder of an instance into another instance.

use launcher_domain::instance::InstanceId;

use super::InstanceStoreError;

/// Copies what the player owns in an instance (`instances/<id>/game`: worlds, options,
/// screenshots) into a new instance.
pub trait GameFolderCopier: Sync {
    /// Copies the game folder of `from` into the game folder of `to`, which must not have one.
    /// Symbolic links are never followed (they are left out). An instance that was never
    /// played has no game folder: then there is nothing to copy and it is not an error. When
    /// it fails, nothing is left behind in `to`.
    ///
    /// # Errors
    /// Returns [`InstanceStoreError::Storage`] when the copy cannot be completed.
    fn copy_game(&self, from: &InstanceId, to: &InstanceId) -> Result<(), InstanceStoreError>;
}

impl<C: GameFolderCopier + ?Sized> GameFolderCopier for &C {
    fn copy_game(&self, from: &InstanceId, to: &InstanceId) -> Result<(), InstanceStoreError> {
        (**self).copy_game(from, to)
    }
}
