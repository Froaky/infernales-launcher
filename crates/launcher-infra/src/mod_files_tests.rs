use launcher_domain::relative_path::RelativePath;

use super::*;
use crate::testing::TempDir;

fn id() -> InstanceId {
    InstanceId::from_bits(1)
}

fn name(raw: &str) -> ModFileName {
    ModFileName::sanitize(raw).unwrap()
}

fn mods_folder(dir: &TempDir) -> PathBuf {
    dir.path().join("instances/0000000000000001/game/mods")
}

fn staged_path(leaf: &str) -> RelativePath {
    RelativePath::parse(&format!("instances/0000000000000001/mods-staging/{leaf}")).unwrap()
}

/// Leaves `content` in the staging folder, as a finished download does.
fn stage(dir: &TempDir, leaf: &str, content: &[u8]) -> RelativePath {
    let path = staged_path(leaf);
    let file = resolve(dir.path(), &path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, content).unwrap();
    path
}

fn put(dir: &TempDir, file: &str, content: &[u8]) {
    std::fs::create_dir_all(mods_folder(dir)).unwrap();
    std::fs::write(mods_folder(dir).join(file), content).unwrap();
}

fn read(dir: &TempDir, file: &str) -> Option<Vec<u8>> {
    std::fs::read(mods_folder(dir).join(file)).ok()
}

#[test]
fn an_instance_without_a_mods_folder_has_no_jars() {
    let dir = TempDir::new();

    assert_eq!(LocalModFiles::new(dir.path()).list(&id()), Ok(Vec::new()));
}

#[test]
fn lists_only_jars_with_their_size_and_ignores_folders_and_other_files() {
    let dir = TempDir::new();
    put(&dir, "b.jar", b"12345");
    put(&dir, "A.JAR", b"12");
    put(&dir, "notes.txt", b"x");
    put(&dir, "old.jar.replaced", b"x");
    std::fs::create_dir_all(mods_folder(&dir).join("folder.jar")).unwrap();

    let jars = LocalModFiles::new(dir.path()).list(&id()).unwrap();

    let listed: Vec<_> = jars
        .iter()
        .map(|jar| (jar.name.as_str(), jar.size))
        .collect();
    assert_eq!(listed, [("A.JAR", 2), ("b.jar", 5)]);
}

#[test]
fn moves_the_staged_files_into_the_mods_folder() {
    let dir = TempDir::new();
    let files = LocalModFiles::new(dir.path());
    let first = stage(&dir, "0-iris.jar", b"iris");
    let second = stage(&dir, "1-sodium.jar", b"sodium");

    files
        .publish(
            &id(),
            &[
                StagedMod {
                    staged: first,
                    name: name("iris-1.jar"),
                },
                StagedMod {
                    staged: second,
                    name: name("sodium-1.jar"),
                },
            ],
        )
        .unwrap();

    assert_eq!(read(&dir, "iris-1.jar"), Some(b"iris".to_vec()));
    assert_eq!(read(&dir, "sodium-1.jar"), Some(b"sodium".to_vec()));
    assert_eq!(
        dir.files(),
        [
            "instances/0000000000000001/game/mods/iris-1.jar",
            "instances/0000000000000001/game/mods/sodium-1.jar"
        ]
    );
}

#[test]
fn a_file_of_the_same_name_is_replaced() {
    let dir = TempDir::new();
    put(&dir, "lithium.jar", b"old");
    let staged = stage(&dir, "0-lithium.jar", b"new");

    LocalModFiles::new(dir.path())
        .publish(
            &id(),
            &[StagedMod {
                staged,
                name: name("lithium.jar"),
            }],
        )
        .unwrap();

    assert_eq!(read(&dir, "lithium.jar"), Some(b"new".to_vec()));
    assert_eq!(
        dir.files(),
        ["instances/0000000000000001/game/mods/lithium.jar"]
    );
}

#[test]
fn a_failure_in_the_middle_puts_the_folder_back_as_it_was() {
    let dir = TempDir::new();
    put(&dir, "lithium.jar", b"old");
    let files = LocalModFiles::new(dir.path());
    let first = stage(&dir, "0-iris.jar", b"iris");
    let replacing = stage(&dir, "1-lithium.jar", b"new");
    let missing = staged_path("2-never-downloaded.jar");

    let result = files.publish(
        &id(),
        &[
            StagedMod {
                staged: first,
                name: name("iris.jar"),
            },
            StagedMod {
                staged: replacing,
                name: name("lithium.jar"),
            },
            StagedMod {
                staged: missing,
                name: name("sodium.jar"),
            },
        ],
    );

    assert_eq!(result, Err(StorageError));
    assert_eq!(read(&dir, "iris.jar"), None);
    assert_eq!(read(&dir, "sodium.jar"), None);
    assert_eq!(read(&dir, "lithium.jar"), Some(b"old".to_vec()));
    assert_eq!(
        files
            .list(&id())
            .unwrap()
            .iter()
            .map(|j| j.name.as_str())
            .collect::<Vec<_>>(),
        ["lithium.jar"]
    );
}

#[test]
fn removes_only_the_files_named_and_tolerates_missing_ones() {
    let dir = TempDir::new();
    put(&dir, "mine.jar", b"the player's");
    put(&dir, "iris.jar", b"x");
    let files = LocalModFiles::new(dir.path());

    files
        .remove(&id(), &[name("iris.jar"), name("already-gone.jar")])
        .unwrap();

    assert_eq!(read(&dir, "iris.jar"), None);
    assert_eq!(read(&dir, "mine.jar"), Some(b"the player's".to_vec()));
}

#[test]
fn clears_the_staging_folder_and_nothing_else() {
    let dir = TempDir::new();
    put(&dir, "iris.jar", b"x");
    stage(&dir, "0-half.jar.part", b"partial");
    let files = LocalModFiles::new(dir.path());

    files.clear_staging(&id()).unwrap();
    files.clear_staging(&id()).unwrap();

    assert_eq!(
        dir.files(),
        ["instances/0000000000000001/game/mods/iris.jar"]
    );
}
