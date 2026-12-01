use launcher_app::testing::tuning_contract::{OptionsSubject, check_game_options_store_contract};
use launcher_domain::tuning::OptionKey;

use super::*;
use crate::testing::TempDir;

const CRLF_FIXTURE: &[u8] = include_bytes!("../tests/fixtures/options/options-1.20.1-crlf.txt");
const BOM_FIXTURE: &[u8] =
    include_bytes!("../tests/fixtures/options/options-bom-no-final-newline.txt");
const QUOTED_FIXTURE: &[u8] = include_bytes!("../tests/fixtures/options/options-newer-quoted.txt");

fn id() -> InstanceId {
    InstanceId::from_bits(0xabc)
}

fn change(key: OptionKey, value: &str) -> OptionChange {
    OptionChange {
        key,
        value: value.to_owned(),
    }
}

fn options_path(root: &Path) -> PathBuf {
    root.join("instances")
        .join(id().as_str())
        .join("game")
        .join("options.txt")
}

fn plant(root: &Path, bytes: &[u8]) {
    let path = options_path(root);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
}

fn file_bytes(root: &Path) -> Vec<u8> {
    std::fs::read(options_path(root)).unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[test]
fn honours_the_game_options_store_contract() {
    check_game_options_store_contract(|| {
        let folder = TempDir::new();
        let root = folder.path().to_path_buf();
        OptionsSubject {
            store: FileGameOptionsStore::new(&root),
            instance: id(),
            plant_unreadable: move || plant(&root, &[0xff, 0xfe, 0x00, b':']),
            keep_alive: folder,
        }
    });
}

#[test]
fn reads_the_values_of_a_file_with_windows_line_breaks() {
    let folder = TempDir::new();
    plant(folder.path(), CRLF_FIXTURE);

    let options = FileGameOptionsStore::new(folder.path())
        .read(&id())
        .unwrap()
        .unwrap();

    assert_eq!(options.get(OptionKey::RenderDistance), Some("12"));
    assert_eq!(options.get(OptionKey::MaxFps), Some("120"));
    assert_eq!(options.get(OptionKey::Particles), Some("0"));
    assert_eq!(options.get(OptionKey::GraphicsMode), Some("1"));
}

#[test]
fn reads_the_first_key_of_a_file_that_starts_with_a_byte_order_mark() {
    let folder = TempDir::new();
    plant(folder.path(), BOM_FIXTURE);

    let options = FileGameOptionsStore::new(folder.path())
        .read(&id())
        .unwrap()
        .unwrap();

    assert_eq!(options.get(OptionKey::RenderDistance), Some("10"));
    assert_eq!(options.get(OptionKey::Particles), Some("1"));
}

#[test]
fn reads_values_the_newer_game_writes_as_names_without_understanding_them() {
    let folder = TempDir::new();
    plant(folder.path(), QUOTED_FIXTURE);

    let options = FileGameOptionsStore::new(folder.path())
        .read(&id())
        .unwrap()
        .unwrap();

    assert_eq!(options.get(OptionKey::Particles), Some("\"all\""));
    assert_eq!(options.get(OptionKey::GraphicsMode), Some("\"fancy\""));
}

#[test]
fn changes_only_the_asked_lines_and_keeps_every_other_byte() {
    let folder = TempDir::new();
    plant(folder.path(), CRLF_FIXTURE);

    FileGameOptionsStore::new(folder.path())
        .update(
            &id(),
            &[
                change(OptionKey::RenderDistance, "8"),
                change(OptionKey::Particles, "1"),
            ],
        )
        .unwrap();

    let expected = text(CRLF_FIXTURE)
        .replace("renderDistance:12\r\n", "renderDistance:8\r\n")
        .replace("particles:0\r\n", "particles:1\r\n");
    assert_eq!(text(&file_bytes(folder.path())), expected);
}

#[test]
fn keeps_what_the_game_wrote_that_tuning_does_not_know() {
    let folder = TempDir::new();
    plant(folder.path(), CRLF_FIXTURE);

    FileGameOptionsStore::new(folder.path())
        .update(&id(), &[change(OptionKey::MaxFps, "60")])
        .unwrap();

    let after = text(&file_bytes(folder.path()));
    for kept in [
        "version:3465\r\n",
        "renderClouds:\"true\"\r\n",
        "resourcePacks:[\"vanilla\",\"file/Pack con acentos: ñ.zip\"]\r\n",
        "lastServer:\r\n",
        "soundDevice:\"\"\r\n",
        "key_key.attack:key.mouse.left\r\n",
        "mainHand:\"right\"\r\n",
    ] {
        assert!(after.contains(kept), "{kept:?} was lost");
    }
    assert_eq!(after.lines().count(), text(CRLF_FIXTURE).lines().count());
}

#[test]
fn keeps_the_byte_order_mark_and_adds_a_missing_key_at_the_end() {
    let folder = TempDir::new();
    plant(folder.path(), BOM_FIXTURE);

    FileGameOptionsStore::new(folder.path())
        .update(
            &id(),
            &[
                change(OptionKey::RenderDistance, "8"),
                change(OptionKey::MaxFps, "60"),
            ],
        )
        .unwrap();

    assert_eq!(
        text(&file_bytes(folder.path())),
        "\u{feff}version:3465\nrenderDistance:8\nlang:en_us\nparticles:1\nmaxFps:60"
    );
}

#[test]
fn leaves_a_value_it_does_not_change_in_the_newer_format() {
    let folder = TempDir::new();
    plant(folder.path(), QUOTED_FIXTURE);

    FileGameOptionsStore::new(folder.path())
        .update(&id(), &[change(OptionKey::RenderDistance, "8")])
        .unwrap();

    let expected = text(QUOTED_FIXTURE).replace("renderDistance:12", "renderDistance:8");
    assert_eq!(text(&file_bytes(folder.path())), expected);
}

#[test]
fn a_key_that_appears_twice_is_kept_consistent() {
    let folder = TempDir::new();
    plant(folder.path(), b"maxFps:30\nlang:es_ar\nmaxFps:45\n");

    FileGameOptionsStore::new(folder.path())
        .update(&id(), &[change(OptionKey::MaxFps, "60")])
        .unwrap();

    assert_eq!(
        text(&file_bytes(folder.path())),
        "maxFps:60\nlang:es_ar\nmaxFps:60\n"
    );
}

#[test]
fn creates_the_file_and_its_folders_when_the_game_has_not_written_it_yet() {
    let folder = TempDir::new();
    let store = FileGameOptionsStore::new(folder.path());
    assert_eq!(store.read(&id()), Ok(None));

    store
        .update(&id(), &[change(OptionKey::GraphicsMode, "0")])
        .unwrap();

    assert_eq!(text(&file_bytes(folder.path())), "graphicsMode:0\n");
    assert_eq!(
        folder.files(),
        [format!("instances/{}/game/options.txt", id())]
    );
}

#[test]
fn refuses_a_file_that_is_not_text_and_leaves_it_alone() {
    let folder = TempDir::new();
    let binary = [0xc3, 0x28, 0xa0, 0xa1, b':'];
    plant(folder.path(), &binary);
    let store = FileGameOptionsStore::new(folder.path());

    assert_eq!(store.read(&id()), Err(GameOptionsError::Unreadable));
    assert_eq!(
        store.update(&id(), &[change(OptionKey::MaxFps, "60")]),
        Err(GameOptionsError::Unreadable)
    );
    assert_eq!(file_bytes(folder.path()), binary);
}

#[test]
fn refuses_a_file_larger_than_any_real_options_file() {
    let folder = TempDir::new();
    let huge = vec![b'a'; usize::try_from(MAX_OPTIONS_BYTES).unwrap() + 1];
    plant(folder.path(), &huge);

    assert_eq!(
        FileGameOptionsStore::new(folder.path()).read(&id()),
        Err(GameOptionsError::Unreadable)
    );
}
