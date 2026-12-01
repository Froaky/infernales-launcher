//! Use cases that change an existing instance: its settings and its name.

use launcher_domain::instance::{Instance, InstanceId, InstanceName, InstanceSettings};
use launcher_domain::launch::MemoryAdviceError;

use super::memory_advice::GetMemoryAdvice;
use crate::activity::{Busy, InstanceActivity};
use crate::ports::{InstanceRepository, InstanceStoreError, SystemMemory};

/// Changes the memory, the JVM arguments and the window of an instance. They apply the next
/// time it starts.
pub struct UpdateInstanceSettings<R, M> {
    repository: R,
    memory: GetMemoryAdvice<M>,
    activity: InstanceActivity,
}

impl<R: InstanceRepository, M: SystemMemory> UpdateInstanceSettings<R, M> {
    /// The use case over `repository`, limiting the memory to what `memory` says the computer
    /// has and checking `activity` first.
    #[must_use]
    pub fn new(repository: R, memory: M, activity: InstanceActivity) -> Self {
        Self {
            repository,
            memory: GetMemoryAdvice::new(memory),
            activity,
        }
    }

    /// Replaces the settings of `id` with `settings` and returns the instance.
    ///
    /// # Errors
    /// Returns [`ChangeInstanceError::Busy`] while it installs or plays,
    /// [`ChangeInstanceError::Memory`] when the computer cannot give that much memory, or the
    /// reason the instance cannot be read or written.
    pub fn execute(
        &self,
        id: &InstanceId,
        settings: InstanceSettings,
    ) -> Result<Instance, ChangeInstanceError> {
        let _lease = self.activity.start_maintenance(id)?;
        let instance = self.repository.get(id)?;
        let memory = self.memory.execute().accept(settings.memory)?;
        let changed = instance.with_settings(InstanceSettings { memory, ..settings });
        self.repository.save(&changed)?;
        Ok(changed)
    }
}

/// Changes the name of an instance. The name is only a label: the folder keeps the identifier.
pub struct RenameInstance<R> {
    repository: R,
    activity: InstanceActivity,
}

impl<R: InstanceRepository> RenameInstance<R> {
    /// The use case over `repository`, checking `activity` first.
    #[must_use]
    pub fn new(repository: R, activity: InstanceActivity) -> Self {
        Self {
            repository,
            activity,
        }
    }

    /// Gives `id` the name `name` and returns the instance. Names do not have to be unique.
    ///
    /// # Errors
    /// Returns [`ChangeInstanceError::Busy`] while it installs or plays, or the reason the
    /// instance cannot be read or written.
    pub fn execute(
        &self,
        id: &InstanceId,
        name: InstanceName,
    ) -> Result<Instance, ChangeInstanceError> {
        let _lease = self.activity.start_maintenance(id)?;
        let renamed = self.repository.get(id)?.renamed(name);
        self.repository.save(&renamed)?;
        Ok(renamed)
    }
}

/// Why an instance was not changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ChangeInstanceError {
    /// It is installing, starting or playing.
    #[error(transparent)]
    Busy(#[from] Busy),
    /// The computer cannot give the game that much memory.
    #[error(transparent)]
    Memory(#[from] MemoryAdviceError),
    /// The repository could not read or write it.
    #[error(transparent)]
    Store(#[from] InstanceStoreError),
}

#[cfg(test)]
#[path = "change_instance_tests.rs"]
mod tests;
