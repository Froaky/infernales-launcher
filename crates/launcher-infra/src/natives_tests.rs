use std::io::{Cursor, Write};

use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use super::*;
use crate::testing::TempDir;

const DESTINATION: &str = "shared/versions/1.12.2/natives";

fn path(raw: &str) -> RelativePath {
    RelativePath::parse(raw).unwrap()
}

/// A zip with `entries` (name and content); a name ending in `/` is a folder.
fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default();
    for (name, content) in entries {
        if let Some(folder) = name.strip_suffix('/') {
            writer.add_directory(folder, options).unwrap();
        } else {
            writer.start_file(*name, options).unwrap();
            writer.write_all(content).unwrap();
        }
    }
    writer.finish().unwrap().into_inner()
}

/// Writes `bytes` as the library `jar` and returns it as an archive excluding `META-INF/`.
fn archive(dir: &TempDir, jar: &str, bytes: &[u8]) -> NativeArchive {
    let library = path(&format!("shared/libraries/{jar}"));
    let file = resolve(dir.path(), &library);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, bytes).unwrap();
    NativeArchive {
        path: library,
        excludes: vec!["META-INF/".to_owned()],
    }
}

fn natives_files(dir: &TempDir) -> Vec<String> {
    let mut files: Vec<String> = dir
        .files()
        .into_iter()
        .filter(|file| !file.starts_with("shared/libraries/"))
        .collect();
    files.sort();
    files
}

#[test]
fn unpacks_the_files_of_every_archive_without_the_excluded_entries() {
    let dir = TempDir::new();
    let lwjgl = zip_of(&[
        ("META-INF/", b""),
        ("META-INF/MANIFEST.MF", b"manifest"),
        ("lwjgl64.dll", b"lwjgl"),
        ("OpenAL64.dll", b"openal"),
    ]);
    let jinput = zip_of(&[("jinput-raw_64.dll", b"jinput")]);
    let archives = [
        archive(&dir, "lwjgl-natives-windows.jar", &lwjgl),
        archive(&dir, "jinput-natives-windows.jar", &jinput),
    ];

    ZipNativesExtractor::new(dir.path())
        .extract(&archives, &path(DESTINATION))
        .unwrap();

    assert_eq!(
        natives_files(&dir),
        [
            format!("{DESTINATION}/OpenAL64.dll"),
            format!("{DESTINATION}/jinput-raw_64.dll"),
            format!("{DESTINATION}/lwjgl64.dll"),
        ]
    );
    let dll = std::fs::read(dir.path().join(DESTINATION).join("lwjgl64.dll")).unwrap();
    assert_eq!(dll, b"lwjgl");
}

#[test]
fn replaces_what_a_previous_launch_left() {
    let dir = TempDir::new();
    let old = dir.path().join(DESTINATION).join("old.dll");
    std::fs::create_dir_all(old.parent().unwrap()).unwrap();
    std::fs::write(&old, b"old").unwrap();

    ZipNativesExtractor::new(dir.path())
        .extract(&[], &path(DESTINATION))
        .unwrap();

    assert!(dir.path().join(DESTINATION).is_dir());
    assert_eq!(natives_files(&dir), Vec::<String>::new());
}

#[test]
fn refuses_a_hostile_archive_and_keeps_the_previous_natives() {
    let dir = TempDir::new();
    let kept = dir.path().join(DESTINATION).join("kept.dll");
    std::fs::create_dir_all(kept.parent().unwrap()).unwrap();
    std::fs::write(&kept, b"kept").unwrap();
    for hostile in [
        "../../../evil.dll",
        "/evil.so",
        "C:/evil.dll",
        "a/../../evil.dll",
    ] {
        let bytes = zip_of(&[("good.dll", b"good"), (hostile, b"evil")]);
        let archives = [archive(&dir, "hostile.jar", &bytes)];

        let result = ZipNativesExtractor::new(dir.path()).extract(&archives, &path(DESTINATION));

        assert_eq!(
            result,
            Err(NativesError::UnsafeEntry {
                archive: path("shared/libraries/hostile.jar"),
                entry: hostile.to_owned(),
            }),
            "{hostile}"
        );
        assert_eq!(
            natives_files(&dir),
            [format!("{DESTINATION}/kept.dll")],
            "{hostile}"
        );
    }
    assert!(!dir.path().join("shared/evil.dll").exists());
}

#[test]
fn refuses_a_missing_or_broken_archive() {
    let dir = TempDir::new();
    let broken = archive(&dir, "broken.jar", b"not a zip");
    let missing = NativeArchive {
        path: path("shared/libraries/missing.jar"),
        excludes: Vec::new(),
    };
    let extractor = ZipNativesExtractor::new(dir.path());

    for archive in [broken, missing] {
        let expected = NativesError::Unreadable {
            archive: archive.path.clone(),
        };
        assert_eq!(
            extractor.extract(&[archive], &path(DESTINATION)),
            Err(expected)
        );
    }
}

#[test]
fn refuses_content_larger_than_the_limits() {
    let dir = TempDir::new();
    let bytes = zip_of(&[("a.dll", &[1; 600]), ("b.dll", &[2; 600])]);
    let archives = [archive(&dir, "big.jar", &bytes)];
    let too_large = Err(NativesError::TooLarge {
        archive: path("shared/libraries/big.jar"),
    });
    let small_entries = ZipNativesExtractor {
        limits: Limits {
            entry: 500,
            archive: 10_000,
        },
        ..ZipNativesExtractor::new(dir.path())
    };
    let small_total = ZipNativesExtractor {
        limits: Limits {
            entry: 1000,
            archive: 1000,
        },
        ..ZipNativesExtractor::new(dir.path())
    };

    assert_eq!(
        small_entries.extract(&archives, &path(DESTINATION)),
        too_large
    );
    assert_eq!(
        small_total.extract(&archives, &path(DESTINATION)),
        too_large
    );
    assert_eq!(natives_files(&dir), Vec::<String>::new());
}
