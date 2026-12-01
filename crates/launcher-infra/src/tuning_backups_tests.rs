use launcher_app::ports::{GameOptionsStore, InstanceRepository};
use launcher_app::testing::store_contract::sample_instance;
use launcher_app::testing::tuning_contract::{BackupSubject, check_tuning_backups_contract};
use launcher_domain::launch::Memory;
use launcher_domain::tuning::{OptionChange, OptionKey};

use super::*;
use crate::game_options::FileGameOptionsStore;
use crate::instance_store::JsonInstanceRepository;
use crate::testing::TempDir;

const OPTIONS_BEFORE: &[u8] =
    b"\xef\xbb\xbfrenderDistance:32\r\nlang:es_ar\r\nresourcePacks:[\"a: b\"]";

fn id() -> InstanceId {
    InstanceId::from_bits(0xabc)
}

fn options_path(root: &Path) -> PathBuf {
    root.join("instances")
        .join(id().as_str())
        .join("game")
        .join("options.txt")
}

fn instance_path(root: &Path) -> PathBuf {
    root.join("instances")
        .join(id().as_str())
        .join("instance.json")
}

fn prepare(root: &Path, has_options: bool) {
    let instance = sample_instance(0xabc);
    JsonInstanceRepository::new(root).save(&instance).unwrap();
    if has_options {
        std::fs::create_dir_all(options_path(root).parent().unwrap()).unwrap();
        std::fs::write(options_path(root), OPTIONS_BEFORE).unwrap();
    }
}

fn mutate(root: &Path) {
    let repository = JsonInstanceRepository::new(root);
    let mut instance = repository.get(&id()).unwrap();
    instance.memory = Memory::with_maximum(8192).unwrap();
    repository.save(&instance).unwrap();
    let change = OptionChange {
        key: OptionKey::MaxFps,
        value: "60".to_owned(),
    };
    FileGameOptionsStore::new(root)
        .update(&id(), &[change])
        .unwrap();
}

/// The two files exactly as they are on disk: byte for byte.
fn observe(root: &Path) -> (Vec<u8>, Option<Vec<u8>>) {
    (
        std::fs::read(instance_path(root)).unwrap(),
        std::fs::read(options_path(root)).ok(),
    )
}

#[test]
fn honours_the_tuning_backups_contract() {
    check_tuning_backups_contract(|| {
        let folder = TempDir::new();
        let (for_prepare, for_mutate, for_observe) = (
            folder.path().to_path_buf(),
            folder.path().to_path_buf(),
            folder.path().to_path_buf(),
        );
        BackupSubject {
            backups: FileTuningBackups::new(folder.path()),
            instance: id(),
            prepare: move |has_options| prepare(&for_prepare, has_options),
            mutate: move || mutate(&for_mutate),
            observe: move || observe(&for_observe),
            keep_alive: folder,
        }
    });
}

#[test]
fn restores_the_files_byte_for_byte_with_the_mark_and_the_line_breaks() {
    let folder = TempDir::new();
    prepare(folder.path(), true);
    let before = observe(folder.path());
    let backups = FileTuningBackups::new(folder.path());
    let backup = backups
        .create(&id(), Timestamp::from_unix_seconds(1_764_000_000))
        .unwrap();
    mutate(folder.path());

    backups.restore(&id(), backup).unwrap();

    assert_eq!(observe(folder.path()), before);
    assert_eq!(before.1.as_deref(), Some(OPTIONS_BEFORE));
}

#[test]
fn a_copy_without_options_removes_the_options_the_game_wrote_later() {
    let folder = TempDir::new();
    prepare(folder.path(), false);
    let backups = FileTuningBackups::new(folder.path());
    let backup = backups
        .create(&id(), Timestamp::from_unix_seconds(5))
        .unwrap();
    mutate(folder.path());
    assert!(options_path(folder.path()).exists());

    backups.restore(&id(), backup).unwrap();

    assert!(!options_path(folder.path()).exists());
}

#[test]
fn keeps_each_copy_in_a_folder_named_by_its_date_and_leaves_no_partial_folder() {
    let folder = TempDir::new();
    prepare(folder.path(), true);
    let backups = FileTuningBackups::new(folder.path());

    backups
        .create(&id(), Timestamp::from_unix_seconds(1_764_000_000))
        .unwrap();

    let root = format!("instances/{}/tuning-backups/1764000000", id());
    assert_eq!(
        folder
            .files()
            .into_iter()
            .filter(|file| file.starts_with(&root))
            .collect::<Vec<_>>(),
        [
            format!("{root}/instance.json"),
            format!("{root}/options.txt")
        ]
    );
    assert!(folder.files().iter().all(|file| !file.contains(".part")));
}

#[test]
fn moves_a_copy_forward_when_the_second_is_taken_twice() {
    let folder = TempDir::new();
    prepare(folder.path(), false);
    let backups = FileTuningBackups::new(folder.path());

    let first = backups
        .create(&id(), Timestamp::from_unix_seconds(10))
        .unwrap();
    let second = backups
        .create(&id(), Timestamp::from_unix_seconds(10))
        .unwrap();

    assert_eq!(first.taken_at.unix_seconds(), 10);
    assert_eq!(second.taken_at.unix_seconds(), 11);
    assert_eq!(backups.latest(&id()), Ok(Some(second)));
}

#[test]
fn ignores_foreign_and_unfinished_folders_when_looking_for_the_latest() {
    let folder = TempDir::new();
    prepare(folder.path(), false);
    let backups = FileTuningBackups::new(folder.path());
    let first = backups
        .create(&id(), Timestamp::from_unix_seconds(10))
        .unwrap();
    let base = folder
        .path()
        .join("instances")
        .join(id().as_str())
        .join("tuning-backups");
    std::fs::create_dir_all(base.join("99.part")).unwrap();
    std::fs::create_dir_all(base.join("notes")).unwrap();

    assert_eq!(backups.latest(&id()), Ok(Some(first)));
}

#[test]
fn does_not_restore_an_incomplete_copy() {
    let folder = TempDir::new();
    prepare(folder.path(), false);
    let backups = FileTuningBackups::new(folder.path());
    let base = folder
        .path()
        .join("instances")
        .join(id().as_str())
        .join("tuning-backups");
    std::fs::create_dir_all(base.join("20")).unwrap();

    let result = backups.restore(
        &id(),
        TuningBackup {
            taken_at: Timestamp::from_unix_seconds(20),
        },
    );

    assert_eq!(result, Err(TuningBackupError::NotFound));
}

#[test]
fn refuses_to_copy_an_instance_that_has_no_description() {
    let folder = TempDir::new();
    let backups = FileTuningBackups::new(folder.path());

    let result = backups.create(&id(), Timestamp::from_unix_seconds(1));

    assert_eq!(result, Err(TuningBackupError::Storage));
    assert!(folder.files().is_empty(), "{:?}", folder.files());
}
