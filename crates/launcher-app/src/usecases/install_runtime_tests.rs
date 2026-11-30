use launcher_domain::integrity::Sha1Hex;
use launcher_domain::java_runtime::{
    RuntimeEntry, RuntimeEntryKind, RuntimeListing, RuntimeManifest, RuntimeRelease,
};
use launcher_domain::version::details::Download;
use launcher_domain::version::rules::{Arch, OsName};

use super::*;
use crate::ports::Sha1Hasher;
use crate::testing::{
    FakeDownloader, FakeSha1, InMemoryDisk, InMemoryJavaRuntimeSource, RecordingProgress,
    RecordingRuntimeFiles,
};

const MANIFEST_URL: &str = "https://piston-meta.mojang.com/v1/packages/m/manifest.json";
const JAVA_URL: &str = "https://piston-data.mojang.com/v1/objects/j/java";
const LICENSE_URL: &str = "https://piston-data.mojang.com/v1/objects/l/LICENSE";
const JAVA: &[u8] = b"java program";
const LICENSE: &[u8] = b"license text";
const ROOT: &str = "shared/runtimes/java-runtime-gamma";

fn path(raw: &str) -> RelativePath {
    RelativePath::parse(raw).unwrap()
}

fn download(url: &str, content: &[u8]) -> Download {
    Download {
        url: url.to_owned(),
        sha1: FakeSha1.sha1(content),
        size: content.len() as u64,
    }
}

fn file(raw: &str, url: &str, content: &[u8], is_executable: bool) -> RuntimeEntry {
    RuntimeEntry {
        path: path(raw),
        kind: RuntimeEntryKind::File {
            download: download(url, content),
            is_executable,
        },
    }
}

fn manifest() -> RuntimeManifest {
    RuntimeManifest {
        entries: vec![
            RuntimeEntry {
                path: path("lib/empty"),
                kind: RuntimeEntryKind::Directory,
            },
            file("bin/java", JAVA_URL, JAVA, true),
            file("legal/base/LICENSE", LICENSE_URL, LICENSE, false),
            RuntimeEntry {
                path: path("legal/compiler/LICENSE"),
                kind: RuntimeEntryKind::Link {
                    target: "../base/LICENSE".to_owned(),
                    resolved: path("legal/base/LICENSE"),
                },
            },
        ],
    }
}

fn source() -> InMemoryJavaRuntimeSource {
    let listing = RuntimeListing {
        releases: vec![RuntimeRelease {
            platform: "linux".to_owned(),
            component: "java-runtime-gamma".to_owned(),
            manifest: Download {
                url: MANIFEST_URL.to_owned(),
                sha1: Sha1Hex::from_bytes([0; 20]),
                size: 1,
            },
        }],
    };
    InMemoryJavaRuntimeSource::with_listing(listing).serve(MANIFEST_URL, manifest())
}

struct Setup {
    disk: InMemoryDisk<FakeSha1>,
    use_case: InstallRuntime<
        FakeDownloader<FakeSha1>,
        InMemoryDisk<FakeSha1>,
        InMemoryJavaRuntimeSource,
        RecordingRuntimeFiles<FakeSha1>,
    >,
}

fn setup() -> Setup {
    let disk = InMemoryDisk::new(FakeSha1);
    let downloader = FakeDownloader::new(disk.clone())
        .serve(JAVA_URL, JAVA)
        .serve(LICENSE_URL, LICENSE);
    let runtime_files = RecordingRuntimeFiles::new(disk.clone());
    Setup {
        use_case: InstallRuntime::new(downloader, disk.clone(), source(), runtime_files),
        disk,
    }
}

fn java(component: &str) -> JavaRequirement {
    JavaRequirement {
        component: component.to_owned(),
        major_version: 17,
    }
}

fn target<'a>(java: &'a JavaRequirement, environment: &'a Environment) -> RuntimeTarget<'a> {
    RuntimeTarget {
        java,
        environment,
        verification: Verification::Quick,
    }
}

#[tokio::test]
async fn installs_the_files_then_folders_permissions_and_links() {
    let setup = setup();
    let linux = Environment::new(OsName::Linux, Arch::X86_64);
    let gamma = java("java-runtime-gamma");

    let report = setup
        .use_case
        .install(
            target(&gamma, &linux),
            &RecordingProgress::new(),
            &CancellationToken::new(),
        )
        .await
        .unwrap();

    assert_eq!(report.downloaded_files, 2);
    assert_eq!(
        setup.disk.read(&path(&format!("{ROOT}/bin/java"))).unwrap(),
        JAVA
    );
    assert_eq!(
        setup.use_case.runtime_files.operations(),
        [
            format!("dir {ROOT}/lib/empty"),
            format!("exec {ROOT}/bin/java"),
            format!("link {ROOT}/legal/compiler/LICENSE -> ../base/LICENSE"),
        ]
    );
}

#[tokio::test]
async fn downloads_nothing_the_second_time() {
    let setup = setup();
    let linux = Environment::new(OsName::Linux, Arch::X86_64);
    let gamma = java("java-runtime-gamma");
    let cancel = CancellationToken::new();
    let progress = RecordingProgress::new();
    setup
        .use_case
        .install(target(&gamma, &linux), &progress, &cancel)
        .await
        .unwrap();

    let plan = setup.use_case.plan(target(&gamma, &linux)).await.unwrap();

    assert_eq!(plan.pending, []);
    assert_eq!(plan.satisfied.len(), 2);
    assert_eq!(plan.satisfied_bytes(), (JAVA.len() + LICENSE.len()) as u64);
}

#[tokio::test]
async fn plans_without_writing_anything() {
    let setup = setup();
    let linux = Environment::new(OsName::Linux, Arch::X86_64);
    let gamma = java("java-runtime-gamma");

    let plan = setup.use_case.plan(target(&gamma, &linux)).await.unwrap();

    assert_eq!(plan.pending.len(), 2);
    assert_eq!(setup.disk.paths(), Vec::<String>::new());
    assert_eq!(
        setup.use_case.runtime_files.operations(),
        Vec::<String>::new()
    );
}

#[tokio::test]
async fn fails_when_no_runtime_is_published_for_the_system() {
    let setup = setup();
    let windows = Environment::new(OsName::Windows, Arch::X86_64);
    let gamma = java("java-runtime-gamma");
    let legacy = java("jre-legacy");
    let linux = Environment::new(OsName::Linux, Arch::X86_64);

    for (java, environment) in [(&gamma, &windows), (&legacy, &linux)] {
        let result = setup.use_case.plan(target(java, environment)).await;
        assert_eq!(
            result,
            Err(RuntimeInstallError::NotPublished {
                component: java.component.clone()
            })
        );
    }
}

#[tokio::test]
async fn stops_before_the_folders_and_links_when_a_download_fails() {
    let disk = InMemoryDisk::new(FakeSha1);
    let downloader = FakeDownloader::new(disk.clone()).serve(JAVA_URL, b"tampered java");
    let runtime_files = RecordingRuntimeFiles::new(disk.clone());
    let use_case = InstallRuntime::new(downloader, disk, source(), runtime_files);
    let linux = Environment::new(OsName::Linux, Arch::X86_64);
    let gamma = java("java-runtime-gamma");

    let result = use_case
        .install(
            target(&gamma, &linux),
            &RecordingProgress::new(),
            &CancellationToken::new(),
        )
        .await;

    assert!(matches!(result, Err(RuntimeInstallError::Download { .. })));
    assert_eq!(use_case.runtime_files.operations(), Vec::<String>::new());
}
