//! Use case: duplicate an instance together with its worlds.

use launcher_domain::instance::{Instance, InstanceId, InstanceName};

use crate::activity::{Busy, InstanceActivity};
use crate::ports::{
    GameFolderCopier, InstanceIds, InstanceModsStore, InstanceRepository, InstanceStoreError,
    ModsStoreError, WallClock,
};

/// What [`DuplicateInstance`] needs from the outside world.
pub struct DuplicatePorts<R, I, W, C, M> {
    /// Where instances are kept.
    pub repository: R,
    /// Names the copy.
    pub ids: I,
    /// Dates the copy.
    pub clock: W,
    /// Copies the game folder.
    pub copier: C,
    /// Remembers which mods Infernales installed, so the copy keeps knowing its own.
    pub mods: M,
}

/// Duplicates an instance: same version, loader and settings, a copy of its game folder
/// (worlds, options, screenshots, mods) and of the list of mods Infernales installed. The copy is a new instance with its own identifier and
/// folder; the name is only a label, so it may repeat the original's.
pub struct DuplicateInstance<R, I, W, C, M> {
    ports: DuplicatePorts<R, I, W, C, M>,
    activity: InstanceActivity,
}

impl<R, I, W, C, M> DuplicateInstance<R, I, W, C, M>
where
    R: InstanceRepository,
    I: InstanceIds,
    W: WallClock,
    C: GameFolderCopier,
    M: InstanceModsStore,
{
    /// The use case over `ports`, checking `activity` first.
    #[must_use]
    pub fn new(ports: DuplicatePorts<R, I, W, C, M>, activity: InstanceActivity) -> Self {
        Self { ports, activity }
    }

    /// Copies `source` as a new instance named `name`. The source is reserved while it is
    /// copied, so nothing can change under the copy.
    ///
    /// # Errors
    /// Returns [`DuplicateInstanceError::Busy`] while the source installs or plays, or the
    /// reason it cannot be read or the copy cannot be made. When it fails nothing is left of
    /// the copy.
    pub fn execute(
        &self,
        source: &InstanceId,
        name: InstanceName,
    ) -> Result<Instance, DuplicateInstanceError> {
        let _lease = self.activity.start_maintenance(source)?;
        let original = self.ports.repository.get(source)?;
        let copy = original.copy_as(self.ports.ids.new_id(), name, self.ports.clock.now());
        self.ports.copier.copy_game(source, &copy.id)?;
        if let Err(error) = self.finish(source, &copy) {
            // The folder was copied but the copy is incomplete: do not leave it behind.
            let _ = self.ports.repository.delete(&copy.id);
            return Err(error);
        }
        Ok(copy)
    }

    /// What is left once the game folder is copied: the list of mods and the description.
    fn finish(&self, source: &InstanceId, copy: &Instance) -> Result<(), DuplicateInstanceError> {
        self.ports.mods.copy(source, &copy.id)?;
        self.ports.repository.save(copy)?;
        Ok(())
    }
}

/// Why an instance was not duplicated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DuplicateInstanceError {
    /// The source is installing, starting or playing.
    #[error(transparent)]
    Busy(#[from] Busy),
    /// The source cannot be read, or the copy cannot be written.
    #[error(transparent)]
    Store(#[from] InstanceStoreError),
    /// The list of mods of the source cannot be read, or the copy cannot be written.
    #[error(transparent)]
    Mods(#[from] ModsStoreError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::InstanceModsStore;
    use crate::testing::store_contract::{Damage, sample_instance};
    use crate::testing::{
        FixedWallClock, InMemoryInstances, InMemoryModsStore, ModsDamage,
        RecordingGameFolderCopier, SequentialIds,
    };

    fn source_id() -> InstanceId {
        InstanceId::from_bits(100)
    }

    fn source() -> Instance {
        Instance {
            id: source_id(),
            last_played: Some(launcher_domain::instance::Timestamp::from_unix_seconds(5)),
            ..sample_instance(100)
        }
    }

    fn name(text: &str) -> InstanceName {
        InstanceName::parse(text).unwrap()
    }

    struct Fixture {
        repository: InMemoryInstances,
        copier: RecordingGameFolderCopier,
        mods: InMemoryModsStore,
        activity: InstanceActivity,
    }

    impl Fixture {
        fn new() -> Self {
            Self {
                repository: InMemoryInstances::with([source()]),
                copier: RecordingGameFolderCopier::new(),
                mods: InMemoryModsStore::new(),
                activity: InstanceActivity::new(),
            }
        }

        fn duplicate(
            &self,
        ) -> DuplicateInstance<
            &InMemoryInstances,
            SequentialIds,
            FixedWallClock,
            &RecordingGameFolderCopier,
            &InMemoryModsStore,
        > {
            DuplicateInstance::new(
                DuplicatePorts {
                    repository: &self.repository,
                    ids: SequentialIds::new(),
                    clock: FixedWallClock::at(900),
                    copier: &self.copier,
                    mods: &self.mods,
                },
                self.activity.clone(),
            )
        }
    }

    #[test]
    fn copies_the_instance_under_a_new_identifier_with_its_game_folder() {
        let fixture = Fixture::new();

        let copy = fixture
            .duplicate()
            .execute(&source_id(), name("Copy"))
            .unwrap();

        assert_eq!(copy.id, InstanceId::from_bits(1));
        assert_eq!(copy.name.as_str(), "Copy");
        assert_eq!(copy.created_at.unix_seconds(), 900);
        assert_eq!(copy.last_played, None);
        assert_eq!(copy.version, source().version);
        assert_eq!(copy.settings(), source().settings());
        assert_eq!(fixture.repository.get(&copy.id), Ok(copy.clone()));
        assert_eq!(fixture.repository.get(&source_id()), Ok(source()));
        assert_eq!(fixture.copier.copies(), [(source_id(), copy.id)]);
    }

    #[test]
    fn the_copy_keeps_knowing_which_mods_are_the_launchers() {
        use launcher_domain::integrity::Sha512Hex;
        use launcher_domain::mods::{
            InstallReason, InstalledMod, InstalledMods, ModFileName, ModVersionId, ProjectId,
        };
        let fixture = Fixture::new();
        let list = InstalledMods::new(vec![InstalledMod {
            project: ProjectId::parse("sodium").unwrap(),
            slug: "sodium".to_owned(),
            title: "Sodium".to_owned(),
            version: ModVersionId::parse("v1").unwrap(),
            version_number: "1".to_owned(),
            file_name: ModFileName::sanitize("sodium.jar").unwrap(),
            sha512: Sha512Hex::from_bytes([1; 64]),
            size: 10,
            reason: InstallReason::Chosen,
            requires: Vec::new(),
            incompatible: Vec::new(),
        }]);
        fixture.mods.save(&source_id(), &list).unwrap();

        let copy = fixture
            .duplicate()
            .execute(&source_id(), name("Copy"))
            .unwrap();

        assert_eq!(fixture.mods.load(&copy.id), Ok(list.clone()));
        assert_eq!(fixture.mods.load(&source_id()), Ok(list));
    }

    #[test]
    fn saves_nothing_when_the_list_of_mods_cannot_be_copied() {
        let fixture = Fixture::new();
        fixture.mods.plant(&source_id(), ModsDamage::Corrupt);

        assert_eq!(
            fixture.duplicate().execute(&source_id(), name("Copy")),
            Err(DuplicateInstanceError::Mods(ModsStoreError::Corrupt))
        );

        assert_eq!(fixture.repository.list().map(|list| list.len()), Ok(1));
    }

    #[test]
    fn a_copy_of_a_fabric_instance_keeps_its_loader_build() {
        let fabric = Instance {
            loader: launcher_domain::instance::Loader::Fabric {
                loader_version: launcher_domain::loader::LoaderVersion::parse("0.20.1").unwrap(),
            },
            ..source()
        };
        let fixture = Fixture::new();
        fixture.repository.save(&fabric).unwrap();

        let copy = fixture
            .duplicate()
            .execute(&source_id(), name("Copy"))
            .unwrap();

        assert_eq!(copy.loader, fabric.loader);
        assert_eq!(copy.launch_version(), fabric.launch_version());
    }

    #[test]
    fn the_name_may_repeat_the_original() {
        let fixture = Fixture::new();

        let copy = fixture
            .duplicate()
            .execute(&source_id(), source().name)
            .unwrap();

        assert_eq!(copy.name, source().name);
        assert_ne!(copy.id, source_id());
    }

    #[test]
    fn refuses_a_source_that_installs_or_plays_before_copying_anything() {
        let fixture = Fixture::new();
        let operation = fixture.activity.start_operation(&source_id()).unwrap();

        assert_eq!(
            fixture.duplicate().execute(&source_id(), name("Copy")),
            Err(DuplicateInstanceError::Busy(Busy::OperationRunning))
        );
        operation.mark_game_running();
        assert_eq!(
            fixture.duplicate().execute(&source_id(), name("Copy")),
            Err(DuplicateInstanceError::Busy(Busy::GameRunning))
        );

        assert_eq!(fixture.copier.copies(), []);
        assert_eq!(fixture.repository.list().map(|list| list.len()), Ok(1));
    }

    #[test]
    fn frees_the_source_when_it_is_done() {
        let fixture = Fixture::new();

        fixture
            .duplicate()
            .execute(&source_id(), name("Copy"))
            .unwrap();

        assert!(fixture.activity.start_operation(&source_id()).is_ok());
    }

    #[test]
    fn refuses_a_missing_or_damaged_source() {
        let fixture = Fixture::new();
        let damaged = InstanceId::from_bits(7);
        fixture.repository.plant(&damaged, Damage::Corrupt);

        assert_eq!(
            fixture
                .duplicate()
                .execute(&InstanceId::from_bits(8), name("Copy")),
            Err(DuplicateInstanceError::Store(InstanceStoreError::NotFound))
        );
        assert_eq!(
            fixture.duplicate().execute(&damaged, name("Copy")),
            Err(DuplicateInstanceError::Store(InstanceStoreError::Corrupt))
        );
        assert_eq!(fixture.copier.copies(), []);
    }

    #[test]
    fn saves_nothing_when_the_game_folder_cannot_be_copied() {
        let fixture = Fixture::new();
        fixture.copier.fail_from_now_on();

        assert_eq!(
            fixture.duplicate().execute(&source_id(), name("Copy")),
            Err(DuplicateInstanceError::Store(InstanceStoreError::Storage))
        );

        assert_eq!(fixture.repository.list().map(|list| list.len()), Ok(1));
    }
}
