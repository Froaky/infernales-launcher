use super::*;
use crate::integrity::Sha1Hex;

const HASH: &str = "1909c04288dd294dd539723c0ca3289656ade95d";

fn path(raw: &str) -> RelativePath {
    RelativePath::parse(raw).unwrap()
}

fn file(raw: &str, is_executable: bool) -> RuntimeEntry {
    RuntimeEntry {
        path: path(raw),
        kind: RuntimeEntryKind::File {
            download: Download {
                url: format!("https://piston-data.mojang.com/v1/objects/{HASH}/x"),
                sha1: Sha1Hex::parse(HASH).unwrap(),
                size: 3244,
            },
            is_executable,
        },
    }
}

#[test]
fn picks_the_platform_of_each_system() {
    let names = |os, arch| -> Vec<&str> {
        JavaPlatform::candidates(&Environment::new(os, arch))
            .into_iter()
            .map(JavaPlatform::mojang_name)
            .collect()
    };
    assert_eq!(names(OsName::Windows, Arch::X86_64), ["windows-x64"]);
    assert_eq!(names(OsName::Windows, Arch::X86), ["windows-x86"]);
    assert_eq!(names(OsName::Linux, Arch::X86_64), ["linux"]);
    assert_eq!(names(OsName::Linux, Arch::X86), ["linux-i386"]);
    assert_eq!(names(OsName::MacOs, Arch::X86_64), ["mac-os"]);
}

#[test]
fn falls_back_to_the_x64_runtime_on_arm_systems() {
    let mac = Environment::new(OsName::MacOs, Arch::Arm64);
    let windows = Environment::new(OsName::Windows, Arch::Arm64);
    assert_eq!(
        JavaPlatform::candidates(&mac),
        [JavaPlatform::MacOsArm64, JavaPlatform::MacOs]
    );
    assert_eq!(
        JavaPlatform::candidates(&windows),
        [JavaPlatform::WindowsArm64, JavaPlatform::WindowsX64]
    );
}

#[test]
fn has_no_platform_for_unknown_systems() {
    let linux_arm = Environment::new(OsName::Linux, Arch::Arm64);
    let other = Environment::new(OsName::Other("freebsd".to_owned()), Arch::X86_64);
    assert_eq!(JavaPlatform::candidates(&linux_arm), []);
    assert_eq!(JavaPlatform::candidates(&other), []);
}

#[test]
fn places_the_java_program_of_each_system() {
    let program = |os| java_executable("jre-legacy", &os).unwrap().to_string();
    assert_eq!(
        program(OsName::Windows),
        "shared/runtimes/jre-legacy/bin/java.exe"
    );
    assert_eq!(
        program(OsName::Linux),
        "shared/runtimes/jre-legacy/bin/java"
    );
    assert_eq!(
        program(OsName::MacOs),
        "shared/runtimes/jre-legacy/jre.bundle/Contents/Home/bin/java"
    );
}

#[test]
fn refuses_unsafe_component_names() {
    assert!(java_executable("../evil", &OsName::Windows).is_err());
    assert!(RuntimeInstallation::for_component("a/b", &RuntimeManifest::default()).is_err());
}

fn sample_manifest() -> RuntimeManifest {
    RuntimeManifest {
        entries: vec![
            RuntimeEntry {
                path: path("bin"),
                kind: RuntimeEntryKind::Directory,
            },
            file("bin/java", true),
            file("legal/java.base/LICENSE", false),
            RuntimeEntry {
                path: path("legal/java.compiler/LICENSE"),
                kind: RuntimeEntryKind::Link {
                    target: "../java.base/LICENSE".to_owned(),
                    resolved: path("legal/java.base/LICENSE"),
                },
            },
        ],
    }
}

#[test]
fn places_every_entry_under_the_runtime_folder() {
    let manifest = sample_manifest();

    let installation = RuntimeInstallation::for_component("java-runtime-gamma", &manifest).unwrap();

    let root = "shared/runtimes/java-runtime-gamma";
    assert_eq!(installation.directories, [path(&format!("{root}/bin"))]);
    assert_eq!(
        installation.executables,
        [path(&format!("{root}/bin/java"))]
    );
    let destinations: Vec<&str> = installation
        .files
        .iter()
        .map(|file| file.destination.as_str())
        .collect();
    assert_eq!(
        destinations,
        [
            format!("{root}/bin/java"),
            format!("{root}/legal/java.base/LICENSE")
        ]
    );
    assert!(
        installation
            .files
            .iter()
            .all(|file| file.kind == FileKind::RuntimeFile && file.size == Some(3244))
    );
    assert_eq!(
        installation.links,
        [RuntimeLink {
            path: path(&format!("{root}/legal/java.compiler/LICENSE")),
            target: "../java.base/LICENSE".to_owned(),
            resolved: path(&format!("{root}/legal/java.base/LICENSE")),
        }]
    );
}

#[test]
fn resolves_a_link_target_relative_to_its_folder() {
    let link = path("legal/java.compiler/LICENSE");
    assert_eq!(
        resolve_link(&link, "../java.base/LICENSE").unwrap(),
        path("legal/java.base/LICENSE")
    );
    assert_eq!(
        resolve_link(&path("bin/link"), "./java").unwrap(),
        path("bin/java")
    );
}

#[test]
fn refuses_link_targets_that_leave_the_runtime_folder() {
    let link = path("legal/java.compiler/LICENSE");
    for target in [
        "../../../etc/passwd",
        "/etc/passwd",
        "C:/Windows",
        r"..\..\x",
        "a//b",
    ] {
        assert!(resolve_link(&link, target).is_err(), "{target}");
    }
    assert!(resolve_link(&path("top"), "..").is_err());
}
