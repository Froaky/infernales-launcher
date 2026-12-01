//! The two families of natives in the real version files, unpacked with the real extractor.
//!
//! The expected counts were computed independently from the raw JSON with a separate script
//! that applies the official launcher's rules for `natives` and `${arch}`.

#![allow(
    clippy::unwrap_used,
    reason = "the fixtures are known to be valid; a failure must stop the test"
)]

mod support;

use std::io::{Cursor, Write};

use launcher_app::ports::NativesExtractor;
use launcher_domain::install::layout;
use launcher_domain::launch::{NativeArchive, native_archives};
use launcher_domain::version::VersionId;
use launcher_domain::version::details::ResolvedVersion;
use launcher_infra::files::resolve;
use launcher_infra::natives::ZipNativesExtractor;
use support::{details, systems};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

fn version(id: &str) -> ResolvedVersion {
    ResolvedVersion::from_details(details(id)).unwrap()
}

fn archive_names(id: &str, system: usize) -> Vec<String> {
    let environment = &systems()[system];
    let mut names: Vec<String> = native_archives(&version(id), environment)
        .unwrap()
        .iter()
        .map(|archive| archive.path.as_str().rsplit('/').next().unwrap().to_owned())
        .collect();
    names.sort();
    names
}

/// The record the extractor keeps in the folder to leave it alone the next time.
const RECORD: &str = ".infernales-natives";

#[test]
fn versions_up_to_1_18_unpack_classifier_jars_of_this_system() {
    let windows = 0;
    let linux = 1;
    let mac = 2;
    assert_eq!(
        archive_names("1.7.10", windows),
        [
            "jinput-platform-2.0.5-natives-windows.jar",
            "lwjgl-platform-2.9.1-natives-windows.jar",
            "twitch-external-platform-4.5-natives-windows-64.jar",
            "twitch-platform-5.16-natives-windows-64.jar",
        ]
    );
    assert_eq!(archive_names("1.7.10", linux).len(), 2);
    assert_eq!(archive_names("1.7.10", mac).len(), 3);
    for system in [windows, linux, mac] {
        assert_eq!(archive_names("1.12.2", system).len(), 3);
        assert_eq!(archive_names("1.16.5", system).len(), 8);
        assert_eq!(archive_names("1.18.2", system).len(), 8);
    }
    assert!(archive_names("1.16.5", mac).contains(&"lwjgl-3.2.1-natives-macos.jar".to_owned()));
}

#[test]
fn versions_from_1_19_have_nothing_to_unpack() {
    for id in ["1.20.1", "26.3", "26.4-pre-2"] {
        for system in 0..systems().len() {
            assert_eq!(archive_names(id, system), Vec::<String>::new(), "{id}");
        }
    }
}

fn jar_with(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, content) in entries {
        writer
            .start_file(*name, SimpleFileOptions::default())
            .unwrap();
        writer.write_all(content).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

fn temp_folder(name: &str) -> std::path::PathBuf {
    let folder =
        std::env::temp_dir().join(format!("infernales-natives-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    folder
}

#[test]
fn the_old_family_is_unpacked_without_meta_inf() {
    let root = temp_folder("old");
    let version = version("1.12.2");
    let archives: Vec<NativeArchive> = native_archives(&version, &systems()[0]).unwrap();
    for archive in &archives {
        let file = resolve(&root, &archive.path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let dll = archive
            .path
            .as_str()
            .rsplit('/')
            .next()
            .unwrap()
            .replace(".jar", ".dll");
        let jar = jar_with(&[("META-INF/MANIFEST.MF", b"m"), (&dll, b"native")]);
        std::fs::write(file, jar).unwrap();
    }
    let destination = layout::natives(&VersionId::parse("1.12.2").unwrap()).unwrap();

    ZipNativesExtractor::new(&root)
        .extract(&archives, &destination)
        .unwrap();

    let mut unpacked: Vec<String> = std::fs::read_dir(resolve(&root, &destination))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name != RECORD)
        .collect();
    unpacked.sort();
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(unpacked.len(), 3);
    assert!(
        unpacked
            .iter()
            .all(|name| name.ends_with("natives-windows.dll"))
    );
}

#[test]
fn the_new_family_only_gets_an_empty_folder() {
    let root = temp_folder("new");
    let version = version("1.20.1");
    let archives = native_archives(&version, &systems()[0]).unwrap();
    let destination = layout::natives(&VersionId::parse("1.20.1").unwrap()).unwrap();

    ZipNativesExtractor::new(&root)
        .extract(&archives, &destination)
        .unwrap();

    let folder = resolve(&root, &destination);
    let entries: Vec<String> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(entries, [RECORD]);
}
