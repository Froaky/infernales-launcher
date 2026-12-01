use launcher_domain::integrity::Sha512Hex;
use launcher_domain::mods::{InstallReason, InstalledMod, InstalledMods, ModFileName};

use super::*;
use crate::testing::TempDir;

fn id(bits: u64) -> InstanceId {
    InstanceId::from_bits(bits)
}

fn installed(slug: &str, reason: InstallReason) -> InstalledMod {
    InstalledMod {
        project: ProjectId::parse(slug).unwrap(),
        slug: slug.to_owned(),
        title: slug.to_uppercase(),
        version: ModVersionId::parse("abcd1234").unwrap(),
        version_number: "1.0+mc1.20.1".to_owned(),
        file_name: ModFileName::sanitize(&format!("{slug}-1.0.jar")).unwrap(),
        sha512: Sha512Hex::from_bytes([0xab; 64]),
        size: 1234,
        reason,
        requires: vec![ProjectId::parse("base").unwrap()],
        incompatible: vec![ProjectId::parse("rival").unwrap()],
    }
}

fn path(dir: &TempDir, instance: &InstanceId) -> std::path::PathBuf {
    dir.path()
        .join("instances")
        .join(instance.as_str())
        .join("mods.json")
}

fn write(dir: &TempDir, instance: &InstanceId, json: &str) {
    let file = path(dir, instance);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, json).unwrap();
}

#[test]
fn an_instance_that_never_had_mods_has_an_empty_list() {
    let dir = TempDir::new();

    assert_eq!(
        JsonModsStore::new(dir.path()).load(&id(1)),
        Ok(InstalledMods::default())
    );
}

#[test]
fn keeps_what_is_saved_in_the_same_order() {
    let dir = TempDir::new();
    let store = JsonModsStore::new(dir.path());
    let list = InstalledMods::new(vec![
        installed("iris", InstallReason::Chosen),
        installed("sodium", InstallReason::Dependency),
    ]);

    store.save(&id(1), &list).unwrap();

    assert_eq!(store.load(&id(1)), Ok(list));
    assert_eq!(store.load(&id(2)), Ok(InstalledMods::default()));
}

#[test]
fn writes_the_documented_format_and_leaves_no_temporary_file() {
    let dir = TempDir::new();
    let store = JsonModsStore::new(dir.path());

    store
        .save(
            &id(1),
            &InstalledMods::new(vec![installed("iris", InstallReason::Chosen)]),
        )
        .unwrap();

    let text = std::fs::read_to_string(path(&dir, &id(1))).unwrap();
    let document: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(document["schema_version"], 1);
    assert_eq!(document["mods"][0]["project"], "iris");
    assert_eq!(document["mods"][0]["reason"], "chosen");
    assert_eq!(document["mods"][0]["requires"][0], "base");
    assert_eq!(document["mods"][0]["sha512"], "ab".repeat(64));
    assert_eq!(dir.files(), ["instances/0000000000000001/mods.json"]);
}

#[test]
fn a_damaged_file_is_reported_and_never_replaced() {
    let dir = TempDir::new();
    write(&dir, &id(1), "{ not json");
    let store = JsonModsStore::new(dir.path());

    assert_eq!(store.load(&id(1)), Err(ModsStoreError::Corrupt));
    assert_eq!(
        store.save(&id(1), &InstalledMods::default()),
        Err(ModsStoreError::Corrupt)
    );
    assert_eq!(
        std::fs::read_to_string(path(&dir, &id(1))).unwrap(),
        "{ not json"
    );
}

#[test]
fn a_file_from_a_newer_launcher_is_neither_read_nor_overwritten() {
    let dir = TempDir::new();
    write(&dir, &id(1), r#"{"schema_version": 9, "mods": []}"#);
    let store = JsonModsStore::new(dir.path());

    assert_eq!(
        store.load(&id(1)),
        Err(ModsStoreError::UnsupportedSchema { version: 9 })
    );
    assert_eq!(
        store.save(&id(1), &InstalledMods::default()),
        Err(ModsStoreError::UnsupportedSchema { version: 9 })
    );
    assert!(
        std::fs::read_to_string(path(&dir, &id(1)))
            .unwrap()
            .contains("\"schema_version\": 9")
    );
}

#[test]
fn one_record_that_cannot_be_read_makes_the_whole_file_damaged() {
    let record = |file_name: &str| {
        format!(
            r#"{{"schema_version":1,"mods":[{{"project":"iris","slug":"iris","title":"Iris","version":"abcd1234","version_number":"1","file_name":"{file_name}","sha512":"{}","size":1,"reason":"chosen"}}]}}"#,
            "ab".repeat(64)
        )
    };
    let dir = TempDir::new();
    let store = JsonModsStore::new(dir.path());

    write(&dir, &id(1), &record("iris.jar"));
    assert_eq!(store.load(&id(1)).unwrap().all().len(), 1);

    // A hand-edited file cannot point the launcher at another path: only the safe form of a
    // name is accepted.
    for hostile in [
        "..\\..\\evil.jar",
        "../evil.jar",
        "con.jar",
        "notes.txt",
        "a:b.jar",
    ] {
        write(&dir, &id(1), &record(hostile));
        assert_eq!(
            store.load(&id(1)),
            Err(ModsStoreError::Corrupt),
            "{hostile}"
        );
    }
    write(&dir, &id(1), &record("iris.jar").replace("ab", "zz"));
    assert_eq!(store.load(&id(1)), Err(ModsStoreError::Corrupt));
}

#[test]
fn copies_the_list_to_another_instance() {
    let dir = TempDir::new();
    let store = JsonModsStore::new(dir.path());
    let list = InstalledMods::new(vec![installed("iris", InstallReason::Chosen)]);
    store.save(&id(1), &list).unwrap();

    store.copy(&id(1), &id(2)).unwrap();
    store.copy(&id(3), &id(4)).unwrap();

    assert_eq!(store.load(&id(2)), Ok(list));
    assert_eq!(store.load(&id(1)).map(|l| l.all().len()), Ok(1));
    assert!(
        !path(&dir, &id(4)).exists(),
        "nothing to copy, nothing created"
    );
}

#[test]
fn a_list_with_many_mods_stays_far_below_the_size_limit() {
    let dir = TempDir::new();
    let store = JsonModsStore::new(dir.path());
    let many: Vec<InstalledMod> = (0..64)
        .map(|n| installed(&format!("mod{n}"), InstallReason::Chosen))
        .collect();

    store.save(&id(1), &InstalledMods::new(many)).unwrap();

    assert!(std::fs::metadata(path(&dir, &id(1))).unwrap().len() < 100 * 1024);
}
