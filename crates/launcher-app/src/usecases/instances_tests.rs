use launcher_domain::instance::InstanceName;

use super::*;
use crate::testing::store_contract::{Damage, sample_instance};
use crate::testing::{FixedWallClock, InMemoryInstances, SequentialIds};

fn new_instance(name: &str) -> NewInstance {
    NewInstance {
        name: InstanceName::parse(name).unwrap(),
        version: VersionId::parse("1.7.10").unwrap(),
        loader: Loader::Vanilla,
        memory: Memory::default(),
    }
}

fn played(bits: u64, created: u64, played: Option<u64>) -> Instance {
    Instance {
        created_at: Timestamp::from_unix_seconds(created),
        last_played: played.map(Timestamp::from_unix_seconds),
        ..sample_instance(bits)
    }
}

#[test]
fn creates_an_instance_with_a_new_id_and_the_current_date() {
    let repository = InMemoryInstances::new();
    let create = CreateInstance::new(&repository, SequentialIds::new(), FixedWallClock::at(77));

    let first = create.execute(new_instance("Survival")).unwrap();
    let second = create.execute(new_instance("Survival")).unwrap();

    assert_eq!(first.id.as_str(), "0000000000000001");
    assert_eq!(second.id.as_str(), "0000000000000002");
    assert_eq!(first.created_at, Timestamp::from_unix_seconds(77));
    assert_eq!(first.last_played, None);
    assert_eq!(first.loader, Loader::Vanilla);
    assert_eq!(repository.get(&first.id), Ok(first));
}

#[test]
fn creates_an_instance_with_the_loader_it_was_asked_for() {
    let repository = InMemoryInstances::new();
    let create = CreateInstance::new(&repository, SequentialIds::new(), FixedWallClock::at(77));
    let loader = Loader::Fabric {
        loader_version: launcher_domain::loader::LoaderVersion::parse("0.20.1").unwrap(),
    };

    let created = create
        .execute(NewInstance {
            loader: loader.clone(),
            ..new_instance("Mods")
        })
        .unwrap();

    assert_eq!(created.loader, loader);
    assert_eq!(repository.get(&created.id), Ok(created));
}

#[test]
fn reports_a_storage_failure_when_creating() {
    let repository = InMemoryInstances::new();
    repository.fail_from_now_on();
    let create = CreateInstance::new(&repository, SequentialIds::new(), FixedWallClock::at(1));

    assert_eq!(
        create.execute(new_instance("Survival")),
        Err(InstanceStoreError::Storage)
    );
}

#[test]
fn lists_played_first_then_newest_then_damaged() {
    let repository = InMemoryInstances::with([
        played(1, 100, None),
        played(2, 50, Some(500)),
        played(3, 300, None),
    ]);
    repository.plant(&InstanceId::from_bits(9), Damage::Corrupt);
    repository.plant(&InstanceId::from_bits(8), Damage::NewerSchema);

    let entries = ListInstances::new(&repository).execute().unwrap();

    let order: Vec<String> = entries
        .iter()
        .map(|entry| match entry {
            InstanceEntry::Readable(instance) => instance.id.to_string(),
            InstanceEntry::Broken { id, .. } => format!("broken {id}"),
        })
        .collect();
    assert_eq!(
        order,
        [
            "0000000000000002",
            "0000000000000003",
            "0000000000000001",
            "broken 0000000000000008",
            "broken 0000000000000009",
        ]
    );
}

#[test]
fn refuses_a_delete_without_confirmation() {
    assert_eq!(
        DeleteConfirmation::from_answer(false),
        Err(ConfirmationRequired)
    );
}

#[test]
fn deletes_a_confirmed_instance_even_when_damaged() {
    let repository = InMemoryInstances::with([sample_instance(1)]);
    repository.plant(&InstanceId::from_bits(2), Damage::Corrupt);
    let delete = DeleteInstance::new(&repository, InstanceActivity::new());
    let yes = DeleteConfirmation::from_answer(true).unwrap();

    delete.execute(&InstanceId::from_bits(1), yes).unwrap();
    delete.execute(&InstanceId::from_bits(2), yes).unwrap();

    assert_eq!(repository.list(), Ok(Vec::new()));
}

#[test]
fn refuses_to_delete_a_busy_instance() {
    let repository = InMemoryInstances::with([sample_instance(1)]);
    let activity = InstanceActivity::new();
    let delete = DeleteInstance::new(&repository, activity.clone());
    let yes = DeleteConfirmation::from_answer(true).unwrap();
    let id = InstanceId::from_bits(1);

    let lease = activity.start_operation(&id).unwrap();
    assert_eq!(
        delete.execute(&id, yes),
        Err(DeleteInstanceError::Busy(Busy::OperationRunning))
    );
    lease.mark_game_running();
    assert_eq!(
        delete.execute(&id, yes),
        Err(DeleteInstanceError::Busy(Busy::GameRunning))
    );
    drop(lease);

    assert_eq!(delete.execute(&id, yes), Ok(()));
}

#[test]
fn reports_a_missing_instance_on_delete() {
    let delete = DeleteInstance::new(InMemoryInstances::new(), InstanceActivity::new());
    let yes = DeleteConfirmation::from_answer(true).unwrap();

    assert_eq!(
        delete.execute(&InstanceId::from_bits(1), yes),
        Err(DeleteInstanceError::Store(InstanceStoreError::NotFound))
    );
}

#[test]
fn records_when_an_instance_was_played() {
    let repository = InMemoryInstances::with([sample_instance(1)]);
    let clock = FixedWallClock::at(900);
    let id = InstanceId::from_bits(1);

    let at = RecordPlayed::new(&repository, &clock).execute(&id).unwrap();

    assert_eq!(at, Timestamp::from_unix_seconds(900));
    assert_eq!(repository.get(&id).unwrap().last_played, Some(at));
}

#[test]
fn does_not_record_a_play_of_a_damaged_instance() {
    let repository = InMemoryInstances::new();
    let id = InstanceId::from_bits(1);
    repository.plant(&id, Damage::Corrupt);

    let result = RecordPlayed::new(&repository, FixedWallClock::at(1)).execute(&id);

    assert_eq!(result, Err(InstanceStoreError::Corrupt));
}

#[test]
fn deletes_a_fabric_instance_like_any_other() {
    let fabric = Instance {
        loader: Loader::Fabric {
            loader_version: launcher_domain::loader::LoaderVersion::parse("0.20.1").unwrap(),
        },
        ..sample_instance(1)
    };
    let repository = InMemoryInstances::with([fabric]);
    let delete = DeleteInstance::new(&repository, InstanceActivity::new());
    let yes = DeleteConfirmation::from_answer(true).unwrap();

    delete.execute(&InstanceId::from_bits(1), yes).unwrap();

    assert_eq!(repository.list(), Ok(Vec::new()));
}
