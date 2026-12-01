use launcher_domain::launch::{DisplayMode, JvmArguments, Memory, Resolution};

use super::*;
use crate::testing::store_contract::{Damage, sample_instance};
use crate::testing::{FixedSystemMemory, InMemoryInstances};

fn id() -> InstanceId {
    InstanceId::from_bits(1)
}

fn new_settings(memory_mb: u32) -> InstanceSettings {
    InstanceSettings {
        memory: Memory::with_maximum(memory_mb).unwrap(),
        jvm_arguments: JvmArguments::parse(["-XX:+UseZGC"]).unwrap(),
        display: DisplayMode::Window(Resolution::new(1920, 1080).unwrap()),
    }
}

fn update<'a>(
    repository: &'a InMemoryInstances,
    total_mb: FixedSystemMemory,
    activity: &InstanceActivity,
) -> UpdateInstanceSettings<&'a InMemoryInstances, FixedSystemMemory> {
    UpdateInstanceSettings::new(repository, total_mb, activity.clone())
}

#[test]
fn updates_the_settings_and_keeps_the_rest() {
    let repository = InMemoryInstances::with([sample_instance(1)]);
    let activity = InstanceActivity::new();

    let changed = update(&repository, FixedSystemMemory::of(16_384), &activity)
        .execute(&id(), new_settings(4096))
        .unwrap();

    assert_eq!(changed.settings(), new_settings(4096));
    assert_eq!(changed.name, sample_instance(1).name);
    assert_eq!(repository.get(&id()), Ok(changed));
}

#[test]
fn refuses_more_memory_than_the_computer_can_give_and_changes_nothing() {
    let repository = InMemoryInstances::with([sample_instance(1)]);

    let result = update(
        &repository,
        FixedSystemMemory::of(4096),
        &InstanceActivity::new(),
    )
    .execute(&id(), new_settings(4096));

    assert_eq!(
        result,
        Err(ChangeInstanceError::Memory(
            MemoryAdviceError::AboveComputer { highest_mb: 3072 }
        ))
    );
    assert_eq!(repository.get(&id()), Ok(sample_instance(1)));
}

#[test]
fn accepts_any_valid_memory_when_the_computer_memory_is_unknown() {
    let repository = InMemoryInstances::with([sample_instance(1)]);

    let result = update(
        &repository,
        FixedSystemMemory::unknown(),
        &InstanceActivity::new(),
    )
    .execute(&id(), new_settings(32_768));

    assert!(result.is_ok());
}

#[test]
fn does_not_change_an_instance_that_installs_or_plays() {
    let repository = InMemoryInstances::with([sample_instance(1)]);
    let activity = InstanceActivity::new();
    let operation = activity.start_operation(&id()).unwrap();

    let result = update(&repository, FixedSystemMemory::of(16_384), &activity)
        .execute(&id(), new_settings(2048));
    assert_eq!(
        result,
        Err(ChangeInstanceError::Busy(Busy::OperationRunning))
    );

    operation.mark_game_running();
    let result = update(&repository, FixedSystemMemory::of(16_384), &activity)
        .execute(&id(), new_settings(2048));
    assert_eq!(result, Err(ChangeInstanceError::Busy(Busy::GameRunning)));
    assert_eq!(repository.get(&id()), Ok(sample_instance(1)));
}

#[test]
fn frees_the_instance_after_changing_it() {
    let repository = InMemoryInstances::with([sample_instance(1)]);
    let activity = InstanceActivity::new();

    update(&repository, FixedSystemMemory::of(16_384), &activity)
        .execute(&id(), new_settings(2048))
        .unwrap();

    assert!(activity.start_operation(&id()).is_ok());
}

#[test]
fn reports_unknown_and_damaged_instances_when_updating() {
    let repository = InMemoryInstances::new();
    repository.plant(&InstanceId::from_bits(2), Damage::Corrupt);
    let activity = InstanceActivity::new();
    let subject = update(&repository, FixedSystemMemory::of(16_384), &activity);

    assert_eq!(
        subject.execute(&id(), new_settings(2048)),
        Err(ChangeInstanceError::Store(InstanceStoreError::NotFound))
    );
    assert_eq!(
        subject.execute(&InstanceId::from_bits(2), new_settings(2048)),
        Err(ChangeInstanceError::Store(InstanceStoreError::Corrupt))
    );
}

#[test]
fn renames_without_changing_the_identifier_or_the_rest() {
    let repository = InMemoryInstances::with([sample_instance(1)]);
    let rename = RenameInstance::new(&repository, InstanceActivity::new());

    let renamed = rename
        .execute(&id(), InstanceName::parse("Creative").unwrap())
        .unwrap();

    assert_eq!(renamed.name.as_str(), "Creative");
    assert_eq!(renamed.id, id());
    assert_eq!(renamed.settings(), sample_instance(1).settings());
    assert_eq!(repository.get(&id()), Ok(renamed));
}

#[test]
fn does_not_rename_an_instance_that_is_busy_or_missing() {
    let repository = InMemoryInstances::with([sample_instance(1)]);
    let activity = InstanceActivity::new();
    let rename = RenameInstance::new(&repository, activity.clone());
    let name = || InstanceName::parse("Creative").unwrap();

    let _operation = activity.start_operation(&id()).unwrap();
    assert_eq!(
        rename.execute(&id(), name()),
        Err(ChangeInstanceError::Busy(Busy::OperationRunning))
    );
    assert_eq!(
        rename.execute(&InstanceId::from_bits(9), name()),
        Err(ChangeInstanceError::Store(InstanceStoreError::NotFound))
    );
    assert_eq!(repository.get(&id()), Ok(sample_instance(1)));
}

#[test]
fn renaming_a_fabric_instance_keeps_its_loader_build() {
    let fabric = Instance {
        loader: launcher_domain::instance::Loader::Fabric {
            loader_version: launcher_domain::loader::LoaderVersion::parse("0.20.1").unwrap(),
        },
        ..sample_instance(1)
    };
    let repository = InMemoryInstances::with([fabric.clone()]);
    let rename = RenameInstance::new(&repository, InstanceActivity::new());

    let renamed = rename
        .execute(&id(), InstanceName::parse("Creative").unwrap())
        .unwrap();

    assert_eq!(renamed.loader, fabric.loader);
    assert_eq!(repository.get(&id()), Ok(renamed));
}
