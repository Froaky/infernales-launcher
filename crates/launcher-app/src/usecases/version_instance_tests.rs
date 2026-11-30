use launcher_domain::instance::InstanceId;

use super::*;
use crate::testing::store_contract::sample_instance;
use crate::testing::{FixedWallClock, InMemoryInstances, RecordingLegacyFolders, SequentialIds};

type Subject =
    VersionInstance<InMemoryInstances, SequentialIds, FixedWallClock, RecordingLegacyFolders>;

fn subject(instances: InMemoryInstances, legacy: &[&str]) -> Subject {
    VersionInstance::new(VersionInstancePorts {
        instances,
        ids: SequentialIds::new(),
        clock: FixedWallClock::at(50),
        legacy: RecordingLegacyFolders::with(legacy),
    })
}

fn version() -> VersionId {
    VersionId::parse("1.7.10").unwrap()
}

fn named_after_version(bits: u64, played: Option<u64>) -> Instance {
    Instance {
        name: InstanceName::parse("1.7.10").unwrap(),
        last_played: played.map(Timestamp::from_unix_seconds),
        ..sample_instance(bits)
    }
}

fn memory(megabytes: u32) -> Memory {
    Memory::with_maximum(megabytes).unwrap()
}

#[test]
fn finds_the_most_recently_played_instance_named_after_the_version() {
    let instances = InMemoryInstances::with([
        named_after_version(10, Some(5)),
        named_after_version(11, Some(9)),
        sample_instance(12),
    ]);

    let found = subject(instances, &[]).find(&version()).unwrap();

    assert_eq!(
        found.map(|instance| instance.id),
        Some(InstanceId::from_bits(11))
    );
}

#[test]
fn ignores_instances_with_another_name_or_version() {
    let other_version = Instance {
        version: VersionId::parse("1.20.1").unwrap(),
        ..named_after_version(10, None)
    };
    let instances = InMemoryInstances::with([sample_instance(1), other_version]);

    assert_eq!(subject(instances, &[]).find(&version()), Ok(None));
}

#[test]
fn creates_the_instance_and_adopts_the_legacy_game_folder() {
    let use_case = subject(InMemoryInstances::new(), &["1.7.10"]);

    let created = use_case.find_or_create(&version(), memory(1024)).unwrap();

    assert_eq!(created.name.as_str(), "1.7.10");
    assert_eq!(created.memory, memory(1024));
    assert_eq!(
        use_case.ports.legacy.adopted(),
        [("1.7.10".to_owned(), created.id.clone())]
    );
    assert_eq!(use_case.find(&version()), Ok(Some(created)));
}

#[test]
fn reuses_the_instance_and_saves_a_new_memory() {
    let use_case = subject(
        InMemoryInstances::with([named_after_version(10, None)]),
        &["1.7.10"],
    );

    let reused = use_case.find_or_create(&version(), memory(4096)).unwrap();

    assert_eq!(reused.id, InstanceId::from_bits(10));
    assert_eq!(
        use_case.ports.instances.get(&reused.id).unwrap().memory,
        memory(4096)
    );
    assert_eq!(
        use_case.ports.legacy.adopted(),
        Vec::new(),
        "only new instances adopt"
    );
}

#[test]
fn previews_a_new_instance_without_saving_it() {
    let use_case = subject(InMemoryInstances::new(), &["1.7.10"]);

    let preview = use_case.find_or_preview(&version(), memory(2048)).unwrap();

    assert_eq!(preview.name.as_str(), "1.7.10");
    assert_eq!(use_case.ports.instances.list(), Ok(Vec::new()));
    assert_eq!(use_case.ports.legacy.adopted(), Vec::new());
}
