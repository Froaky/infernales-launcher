use launcher_app::testing::NEWER_SCHEMA;
use launcher_app::testing::store_contract::{
    Damage, StoreSubject, check_instance_repository_contract, sample_instance,
};

use super::*;
use crate::testing::TempDir;

fn instance_file(root: &Path, id: &str) -> PathBuf {
    root.join("instances").join(id).join("instance.json")
}

fn plant(root: &Path, id: &str, content: &str) {
    let file = instance_file(root, id);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, content).unwrap();
}

fn plant_damage(root: &Path, id: &InstanceId, damage: Damage) {
    let content = match damage {
        Damage::Corrupt => "{ not json".to_owned(),
        Damage::NewerSchema => format!(r#"{{"schema_version": {NEWER_SCHEMA}, "future": true}}"#),
    };
    plant(root, id.as_str(), &content);
}

#[test]
fn honours_the_repository_contract() {
    check_instance_repository_contract(|| {
        let folder = TempDir::new();
        let root = folder.path().to_path_buf();
        StoreSubject {
            store: JsonInstanceRepository::new(&root),
            plant: move |id: &InstanceId, damage| plant_damage(&root, id, damage),
            keep_alive: folder,
        }
    });
}

#[test]
fn writes_the_documented_format() {
    let folder = TempDir::new();
    let repository = JsonInstanceRepository::new(folder.path());
    let instance = sample_instance(0x3f9a_0c1d_2e4b_5a69);

    repository.save(&instance).unwrap();

    let written =
        std::fs::read_to_string(instance_file(folder.path(), "3f9a0c1d2e4b5a69")).unwrap();
    let document: serde_json::Value = serde_json::from_str(&written).unwrap();
    assert_eq!(
        document,
        serde_json::json!({
            "schema_version": 3,
            "id": "3f9a0c1d2e4b5a69",
            "name": "Año nuevo (1.7)",
            "minecraft_version": "1.7.10",
            "loader": { "type": "vanilla" },
            "memory_mb": { "max": 3072 },
            "jvm_arguments": ["-XX:+UseG1GC", "-Dname=a b"],
            "display": { "mode": "window", "width": 1280, "height": 720 },
            "created_at": 1_764_000_000,
            "last_played": null
        })
    );
    assert_eq!(
        folder.files(),
        ["instances/3f9a0c1d2e4b5a69/instance.json"],
        "no temporary file left"
    );
}

#[test]
fn writes_every_display_mode_and_reads_it_back() {
    let folder = TempDir::new();
    let repository = JsonInstanceRepository::new(folder.path());

    for display in [DisplayMode::GameDefault, DisplayMode::Fullscreen] {
        let instance = Instance {
            display,
            ..sample_instance(7)
        };
        repository.save(&instance).unwrap();
        assert_eq!(repository.get(&instance.id), Ok(instance));
    }
}

#[test]
fn loads_a_version_one_instance_with_the_defaults_and_loses_nothing() {
    let folder = TempDir::new();
    plant(
        folder.path(),
        "0000000000000001",
        r#"{"schema_version":1,"id":"0000000000000001","name":"Survival","minecraft_version":"1.20.1",
            "loader":{"type":"vanilla"},"memory_mb":{"max":4096},"created_at":5,"last_played":9}"#,
    );
    let repository = JsonInstanceRepository::new(folder.path());

    let loaded = repository.get(&InstanceId::from_bits(1)).unwrap();

    assert_eq!(loaded.name.as_str(), "Survival");
    assert_eq!(loaded.version.as_str(), "1.20.1");
    assert_eq!(loaded.memory.maximum_mb(), 4096);
    assert_eq!(loaded.created_at, Timestamp::from_unix_seconds(5));
    assert_eq!(loaded.last_played, Some(Timestamp::from_unix_seconds(9)));
    assert!(loaded.jvm_arguments.is_empty());
    assert_eq!(loaded.display, DisplayMode::GameDefault);

    // Saving writes the new format without changing what the player had.
    repository.save(&loaded).unwrap();
    let written =
        std::fs::read_to_string(instance_file(folder.path(), "0000000000000001")).unwrap();
    let document: serde_json::Value = serde_json::from_str(&written).unwrap();
    assert_eq!(document["schema_version"], 3);
    assert_eq!(
        document["display"],
        serde_json::json!({ "mode": "game_default" })
    );
    assert_eq!(repository.get(&loaded.id), Ok(loaded));
}

#[test]
fn reads_an_instance_with_fields_it_does_not_know() {
    let folder = TempDir::new();
    plant(
        folder.path(),
        "0000000000000001",
        r#"{"schema_version":2,"id":"0000000000000001","name":"A","minecraft_version":"1.7.10",
            "loader":{"type":"vanilla"},"memory_mb":{"max":1024},"jvm_arguments":[],
            "display":{"mode":"fullscreen"},"created_at":5,"last_played":9,
            "added_later":"ignored"}"#,
    );

    let instance = JsonInstanceRepository::new(folder.path())
        .get(&InstanceId::from_bits(1))
        .unwrap();

    assert_eq!(instance.last_played, Some(Timestamp::from_unix_seconds(9)));
}

#[test]
fn treats_invalid_fields_as_damage() {
    let id = "0000000000000001";
    let valid = |field: &str, value: &str| {
        let mut document: serde_json::Value = serde_json::json!({
            "schema_version": 2, "id": id, "name": "A", "minecraft_version": "1.7.10",
            "loader": { "type": "vanilla" }, "memory_mb": { "max": 1024 },
            "jvm_arguments": [], "display": { "mode": "game_default" },
            "created_at": 5, "last_played": null
        });
        document[field] = serde_json::from_str(value).unwrap();
        document.to_string()
    };
    for (field, value) in [
        ("id", r#""0000000000000002""#),
        ("name", r#""CON""#),
        ("name", r#""""#),
        ("minecraft_version", r#""""#),
        ("loader", r#"{"type":"forge"}"#),
        ("loader", r#"{"type":"fabric"}"#),
        ("loader", r#"{"type":"fabric","version":""}"#),
        ("loader", r#"{"type":"fabric","version":"../x"}"#),
        ("loader", r#"{"type":"fabric","version":"0.1-beta"}"#),
        ("memory_mb", r#"{"max":1}"#),
        ("jvm_arguments", r#"["-Xmx4G"]"#),
        ("jvm_arguments", r#"[""]"#),
        ("jvm_arguments", r#"["-Da\nb"]"#),
        ("display", r#"{"mode":"window","width":1,"height":720}"#),
        ("display", r#"{"mode":"window","width":1280}"#),
        ("display", r#"{"mode":"maximised"}"#),
        ("created_at", "-1"),
        ("schema_version", "0"),
    ] {
        let folder = TempDir::new();
        plant(folder.path(), id, &valid(field, value));

        let result = JsonInstanceRepository::new(folder.path()).get(&InstanceId::from_bits(1));

        assert_eq!(
            result,
            Err(InstanceStoreError::Corrupt),
            "{field} = {value}"
        );
    }
}

#[test]
fn lists_a_folder_without_description_as_damaged() {
    let folder = TempDir::new();
    std::fs::create_dir_all(folder.path().join("instances/0000000000000007/game/saves")).unwrap();

    let entries = JsonInstanceRepository::new(folder.path()).list().unwrap();

    assert_eq!(
        entries,
        [InstanceEntry::Broken {
            id: InstanceId::from_bits(7),
            problem: InstanceStoreError::Corrupt,
        }]
    );
}

#[test]
fn ignores_folders_and_files_that_are_not_instances() {
    let folder = TempDir::new();
    let instances = folder.path().join("instances");
    for name in [
        "1.7.10/game",
        "..hidden",
        "0000000000000001.deleting",
        "ABCDEF0123456789",
    ] {
        std::fs::create_dir_all(instances.join(name)).unwrap();
    }
    std::fs::write(instances.join("0000000000000002"), b"a file, not a folder").unwrap();

    assert_eq!(
        JsonInstanceRepository::new(folder.path()).list(),
        Ok(Vec::new())
    );
}

#[test]
fn lists_nothing_when_there_is_no_instances_folder() {
    let folder = TempDir::new();
    assert_eq!(
        JsonInstanceRepository::new(folder.path()).list(),
        Ok(Vec::new())
    );
}

#[test]
fn refuses_an_oversized_description() {
    let folder = TempDir::new();
    plant(
        folder.path(),
        "0000000000000001",
        &" ".repeat(1024 * 1024 + 1),
    );

    let result = JsonInstanceRepository::new(folder.path()).get(&InstanceId::from_bits(1));

    assert_eq!(result, Err(InstanceStoreError::Corrupt));
}

#[test]
fn deletes_the_whole_folder_with_its_worlds() {
    let folder = TempDir::new();
    let repository = JsonInstanceRepository::new(folder.path());
    let instance = sample_instance(1);
    repository.save(&instance).unwrap();
    let saves = folder
        .path()
        .join("instances/0000000000000001/game/saves/World/level.dat");
    std::fs::create_dir_all(saves.parent().unwrap()).unwrap();
    std::fs::write(&saves, b"world").unwrap();

    repository.delete(&instance.id).unwrap();

    assert_eq!(folder.files(), Vec::<String>::new());
}

#[test]
fn deleting_never_leaves_the_instances_folder() {
    let folder = TempDir::new();
    let outside = folder.path().join("keep.txt");
    std::fs::write(&outside, b"keep").unwrap();
    let repository = JsonInstanceRepository::new(folder.path().join("data"));
    repository.save(&sample_instance(1)).unwrap();

    repository.delete(&InstanceId::from_bits(1)).unwrap();

    assert!(outside.exists());
    assert!(folder.path().join("data/instances").is_dir());
}

#[test]
fn adopts_the_game_folder_of_the_first_play_command() {
    let folder = TempDir::new();
    let world = folder
        .path()
        .join("instances/1.7.10/game/saves/World/level.dat");
    std::fs::create_dir_all(world.parent().unwrap()).unwrap();
    std::fs::write(&world, b"world").unwrap();
    let repository = JsonInstanceRepository::new(folder.path());
    repository.save(&sample_instance(1)).unwrap();

    let id = InstanceId::from_bits(1);
    assert_eq!(repository.adopt("1.7.10", &id), Ok(true));
    assert_eq!(
        repository.adopt("1.7.10", &id),
        Ok(false),
        "nothing left to adopt"
    );

    assert_eq!(
        folder.files(),
        [
            "instances/0000000000000001/game/saves/World/level.dat",
            "instances/0000000000000001/instance.json",
        ]
    );
}

#[test]
fn never_adopts_an_instance_or_a_hostile_name() {
    let folder = TempDir::new();
    let repository = JsonInstanceRepository::new(folder.path());
    let other = folder
        .path()
        .join("instances/0000000000000002/game/keep.txt");
    std::fs::create_dir_all(other.parent().unwrap()).unwrap();
    std::fs::write(&other, b"keep").unwrap();
    let id = InstanceId::from_bits(1);

    for name in ["0000000000000002", "..", "a/b", "", "C:x"] {
        assert_eq!(repository.adopt(name, &id), Ok(false), "{name:?}");
    }
    assert!(other.exists());
}

#[test]
fn does_not_overwrite_an_existing_game_folder() {
    let folder = TempDir::new();
    for path in [
        "instances/1.7.10/game/old.txt",
        "instances/0000000000000001/game/new.txt",
    ] {
        let file = folder.path().join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, b"x").unwrap();
    }
    let repository = JsonInstanceRepository::new(folder.path());

    assert_eq!(
        repository.adopt("1.7.10", &InstanceId::from_bits(1)),
        Ok(false)
    );
    assert!(folder.path().join("instances/1.7.10/game/old.txt").exists());
}

fn fabric_instance_json(schema_version: u32) -> String {
    format!(
        r#"{{"schema_version":{schema_version},"id":"0000000000000001","name":"Mods",
            "minecraft_version":"1.20.1","loader":{{"type":"fabric","version":"0.20.1"}},
            "memory_mb":{{"max":4096}},"jvm_arguments":[],"display":{{"mode":"game_default"}},
            "created_at":5,"last_played":null}}"#
    )
}

#[test]
fn writes_a_fabric_instance_with_its_loader_build() {
    let folder = TempDir::new();
    let repository = JsonInstanceRepository::new(folder.path());
    let instance = Instance {
        loader: Loader::Fabric {
            loader_version: LoaderVersion::parse("0.20.1").unwrap(),
        },
        ..sample_instance(1)
    };

    repository.save(&instance).unwrap();

    let written =
        std::fs::read_to_string(instance_file(folder.path(), "0000000000000001")).unwrap();
    let document: serde_json::Value = serde_json::from_str(&written).unwrap();
    assert_eq!(
        document["loader"],
        serde_json::json!({ "type": "fabric", "version": "0.20.1" })
    );
    assert_eq!(document["schema_version"], 3);
    assert_eq!(repository.get(&instance.id), Ok(instance));
}

#[test]
fn loads_a_version_two_instance_unchanged_and_saves_it_as_version_three() {
    let folder = TempDir::new();
    plant(
        folder.path(),
        "0000000000000001",
        r#"{"schema_version":2,"id":"0000000000000001","name":"Old","minecraft_version":"1.20.1",
            "loader":{"type":"vanilla"},"memory_mb":{"max":2048},"jvm_arguments":["-Dx=1"],
            "display":{"mode":"fullscreen"},"created_at":5,"last_played":9}"#,
    );
    let repository = JsonInstanceRepository::new(folder.path());

    let loaded = repository.get(&InstanceId::from_bits(1)).unwrap();

    assert_eq!(loaded.loader, Loader::Vanilla);
    assert_eq!(loaded.name.as_str(), "Old");
    assert_eq!(loaded.jvm_arguments.as_slice(), ["-Dx=1"]);
    assert_eq!(loaded.display, DisplayMode::Fullscreen);
    assert_eq!(loaded.last_played, Some(Timestamp::from_unix_seconds(9)));
    repository.save(&loaded).unwrap();
    let written =
        std::fs::read_to_string(instance_file(folder.path(), "0000000000000001")).unwrap();
    let document: serde_json::Value = serde_json::from_str(&written).unwrap();
    assert_eq!(document["schema_version"], 3);
    assert_eq!(repository.get(&loaded.id), Ok(loaded));
}

#[test]
fn reads_a_fabric_instance_of_version_three() {
    let folder = TempDir::new();
    plant(folder.path(), "0000000000000001", &fabric_instance_json(3));

    let loaded = JsonInstanceRepository::new(folder.path())
        .get(&InstanceId::from_bits(1))
        .unwrap();

    assert_eq!(
        loaded.loader,
        Loader::Fabric {
            loader_version: LoaderVersion::parse("0.20.1").unwrap()
        }
    );
}
