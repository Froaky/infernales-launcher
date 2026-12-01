//! Use cases of the instance list: create, list, delete and record a play.

use launcher_domain::instance::{
    Instance, InstanceId, InstanceName, Loader, Timestamp, library_order,
};
use launcher_domain::launch::{DisplayMode, JvmArguments, Memory};
use launcher_domain::version::VersionId;

use crate::activity::{Busy, InstanceActivity};
use crate::ports::{InstanceEntry, InstanceIds, InstanceRepository, InstanceStoreError, WallClock};

/// What the player chooses for a new instance, already validated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewInstance {
    /// Its name.
    pub name: InstanceName,
    /// The Minecraft version it plays. It is checked when it is installed.
    pub version: VersionId,
    /// Its mod loader, with the build to install.
    pub loader: Loader,
    /// Memory for the game.
    pub memory: Memory,
}

/// Creates instances. Nothing is downloaded until the instance is installed or played.
pub struct CreateInstance<R, I, W> {
    repository: R,
    ids: I,
    clock: W,
}

impl<R: InstanceRepository, I: InstanceIds, W: WallClock> CreateInstance<R, I, W> {
    /// The use case over `repository`, naming instances with `ids` and dating them with
    /// `clock`.
    #[must_use]
    pub fn new(repository: R, ids: I, clock: W) -> Self {
        Self {
            repository,
            ids,
            clock,
        }
    }

    /// Creates and stores the instance.
    ///
    /// # Errors
    /// Returns [`InstanceStoreError::Storage`] when it cannot be written.
    pub fn execute(&self, new: NewInstance) -> Result<Instance, InstanceStoreError> {
        let instance = Instance {
            id: self.ids.new_id(),
            name: new.name,
            version: new.version,
            loader: new.loader,
            memory: new.memory,
            jvm_arguments: JvmArguments::default(),
            display: DisplayMode::GameDefault,
            created_at: self.clock.now(),
            last_played: None,
        };
        self.repository.save(&instance)?;
        Ok(instance)
    }
}

/// Lists the instances in the order the library shows them.
pub struct ListInstances<R> {
    repository: R,
}

impl<R: InstanceRepository> ListInstances<R> {
    /// The use case over `repository`.
    #[must_use]
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    /// Readable instances by [`library_order`], then the damaged ones by identifier.
    ///
    /// # Errors
    /// Returns [`InstanceStoreError::Storage`] when the instances cannot be listed.
    pub fn execute(&self) -> Result<Vec<InstanceEntry>, InstanceStoreError> {
        let mut entries = self.repository.list()?;
        entries.sort_by(|a, b| match (a, b) {
            (InstanceEntry::Readable(a), InstanceEntry::Readable(b)) => library_order(a, b),
            (InstanceEntry::Readable(_), InstanceEntry::Broken { .. }) => std::cmp::Ordering::Less,
            (InstanceEntry::Broken { .. }, InstanceEntry::Readable(_)) => {
                std::cmp::Ordering::Greater
            }
            (InstanceEntry::Broken { id: a, .. }, InstanceEntry::Broken { id: b, .. }) => a.cmp(b),
        });
        Ok(entries)
    }
}

/// The player confirmed that deleting an instance deletes its worlds. Deleting requires one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeleteConfirmation(());

impl DeleteConfirmation {
    /// A confirmation from the player's answer to "delete this instance and its worlds?".
    ///
    /// # Errors
    /// Returns [`ConfirmationRequired`] unless the answer is yes.
    pub fn from_answer(is_confirmed: bool) -> Result<Self, ConfirmationRequired> {
        if is_confirmed {
            Ok(Self(()))
        } else {
            Err(ConfirmationRequired)
        }
    }
}

/// Deleting an instance was not confirmed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("deleting an instance and its worlds must be confirmed")]
pub struct ConfirmationRequired;

/// Deletes an instance and its worlds, when it is not busy.
pub struct DeleteInstance<R> {
    repository: R,
    activity: InstanceActivity,
}

impl<R: InstanceRepository> DeleteInstance<R> {
    /// The use case over `repository`, checking `activity` first.
    #[must_use]
    pub fn new(repository: R, activity: InstanceActivity) -> Self {
        Self {
            repository,
            activity,
        }
    }

    /// Deletes the instance `id`, damaged or not.
    ///
    /// # Errors
    /// Returns [`DeleteInstanceError::Busy`] while it installs or plays, or the reason the
    /// repository could not delete it.
    pub fn execute(
        &self,
        id: &InstanceId,
        _confirmation: DeleteConfirmation,
    ) -> Result<(), DeleteInstanceError> {
        let _lease = self.activity.start_maintenance(id)?;
        self.repository.delete(id)?;
        Ok(())
    }
}

/// Why an instance was not deleted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DeleteInstanceError {
    /// It is installing, starting or playing.
    #[error(transparent)]
    Busy(#[from] Busy),
    /// The repository could not delete it.
    #[error(transparent)]
    Store(#[from] InstanceStoreError),
}

/// Remembers when an instance was last played.
pub struct RecordPlayed<R, W> {
    repository: R,
    clock: W,
}

impl<R: InstanceRepository, W: WallClock> RecordPlayed<R, W> {
    /// The use case over `repository`, dating with `clock`.
    #[must_use]
    pub fn new(repository: R, clock: W) -> Self {
        Self { repository, clock }
    }

    /// Sets the last play of `id` to now.
    ///
    /// # Errors
    /// Returns the reason the instance cannot be read or written.
    pub fn execute(&self, id: &InstanceId) -> Result<Timestamp, InstanceStoreError> {
        let mut instance = self.repository.get(id)?;
        let now = self.clock.now();
        instance.last_played = Some(now);
        self.repository.save(&instance)?;
        Ok(now)
    }
}

#[cfg(test)]
#[path = "instances_tests.rs"]
mod tests;
