//! Use case: the instance the CLI plays a version with, named after the version.

use launcher_domain::instance::{
    Instance, InstanceName, InstanceNameError, Loader, Timestamp, library_order,
};
use launcher_domain::launch::{DisplayMode, JvmArguments, Memory};
use launcher_domain::loader::LoaderKind;
use launcher_domain::version::VersionId;

use super::instances::{CreateInstance, NewInstance};
use crate::ports::{
    InstanceEntry, InstanceIds, InstanceRepository, InstanceStoreError, LegacyGameFolders,
    WallClock,
};

/// The adapters [`VersionInstance`] needs.
pub struct VersionInstancePorts<R, I, W, L> {
    /// Where instances are kept.
    pub instances: R,
    /// Names new instances.
    pub ids: I,
    /// Dates new instances.
    pub clock: W,
    /// Game folders of the first `play` command.
    pub legacy: L,
}

/// Finds or creates the instance named after a version, for commands that play a version
/// instead of an instance.
pub struct VersionInstance<R, I, W, L> {
    ports: VersionInstancePorts<R, I, W, L>,
}

impl<R, I, W, L> VersionInstance<R, I, W, L>
where
    R: InstanceRepository,
    I: InstanceIds,
    W: WallClock,
    L: LegacyGameFolders,
{
    /// The use case over `ports`.
    #[must_use]
    pub fn new(ports: VersionInstancePorts<R, I, W, L>) -> Self {
        Self { ports }
    }

    /// The instance that plays `version` with a loader of `kind`, named after them (see
    /// [`implicit_name`]), the most recently played if there are several. Writes nothing.
    ///
    /// # Errors
    /// Returns [`InstanceStoreError::Storage`] when the instances cannot be listed.
    pub fn find(
        &self,
        version: &VersionId,
        kind: LoaderKind,
    ) -> Result<Option<Instance>, InstanceStoreError> {
        let name = implicit_name(version, kind);
        let mut matching: Vec<Instance> = self
            .ports
            .instances
            .list()?
            .into_iter()
            .filter_map(|entry| match entry {
                InstanceEntry::Readable(instance) => Some(instance),
                InstanceEntry::Broken { .. } => None,
            })
            .filter(|instance| {
                &instance.version == version
                    && instance.loader.kind() == kind
                    && instance.name.as_str() == name
            })
            .collect();
        matching.sort_by(library_order);
        Ok(matching.into_iter().next())
    }

    /// What [`VersionInstance::find`] finds for the kind of `loader`, with `memory`;
    /// otherwise a new instance with `loader`. A new vanilla instance adopts the game folder
    /// of the first `play` command for that version, if there is one. Saves the instance when
    /// it is new or its memory changed. An instance that exists keeps the loader build it has.
    ///
    /// # Errors
    /// Returns [`VersionInstanceError::Name`] when the version cannot name an instance, or
    /// the store failure.
    pub fn find_or_create(
        &self,
        version: &VersionId,
        loader: &Loader,
        memory: Memory,
    ) -> Result<Instance, VersionInstanceError> {
        if let Some(instance) = self.find(version, loader.kind())? {
            return Ok(self.with_memory(instance, memory)?);
        }
        let new = NewInstance {
            name: InstanceName::parse(&implicit_name(version, loader.kind()))?,
            version: version.clone(),
            loader: loader.clone(),
            memory,
        };
        let created = self.creator().execute(new)?;
        if loader.kind() == LoaderKind::Vanilla {
            self.ports.legacy.adopt(version.as_str(), &created.id)?;
        }
        Ok(created)
    }

    /// What [`VersionInstance::find`] finds, or an instance that is not saved: for showing
    /// what playing would do without writing anything.
    ///
    /// # Errors
    /// Returns [`VersionInstanceError::Name`] when the version cannot name an instance, or
    /// the store failure.
    pub fn find_or_preview(
        &self,
        version: &VersionId,
        loader: &Loader,
        memory: Memory,
    ) -> Result<Instance, VersionInstanceError> {
        if let Some(instance) = self.find(version, loader.kind())? {
            return Ok(Instance { memory, ..instance });
        }
        Ok(Instance {
            id: self.ports.ids.new_id(),
            name: InstanceName::parse(&implicit_name(version, loader.kind()))?,
            version: version.clone(),
            loader: loader.clone(),
            memory,
            jvm_arguments: JvmArguments::default(),
            display: DisplayMode::GameDefault,
            created_at: self.ports.clock.now(),
            last_played: None::<Timestamp>,
        })
    }

    fn with_memory(
        &self,
        instance: Instance,
        memory: Memory,
    ) -> Result<Instance, InstanceStoreError> {
        if instance.memory == memory {
            return Ok(instance);
        }
        let updated = Instance { memory, ..instance };
        self.ports.instances.save(&updated)?;
        Ok(updated)
    }

    fn creator(&self) -> CreateInstance<&R, &I, &W> {
        CreateInstance::new(&self.ports.instances, &self.ports.ids, &self.ports.clock)
    }
}

/// The name of the instance a command creates for `version` and a loader of `kind`: the version
/// itself without mods, and `<version>-<loader>` with one (`1.20.1-fabric`).
#[must_use]
pub fn implicit_name(version: &VersionId, kind: LoaderKind) -> String {
    match kind {
        LoaderKind::Vanilla => version.as_str().to_owned(),
        LoaderKind::Fabric => format!("{version}-{}", kind.slug()),
    }
}

/// Why the instance of a version could not be found or created.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum VersionInstanceError {
    /// The version identifier is not a valid instance name.
    #[error(transparent)]
    Name(#[from] InstanceNameError),
    /// The store failed.
    #[error(transparent)]
    Store(#[from] InstanceStoreError),
}

#[cfg(test)]
#[path = "version_instance_tests.rs"]
mod tests;
