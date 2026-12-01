use std::sync::LazyLock;

use launcher_domain::install::assets::{AssetIndex, AssetObject};
use launcher_domain::integrity::Sha1Hex;
use launcher_domain::version::VersionId;
use launcher_domain::version::arguments::Arguments;
use launcher_domain::version::details::{AssetIndexRef, Download, JavaRequirement};
use launcher_domain::version::library::{Library, LibraryArtifact};
use launcher_domain::version::maven::MavenCoordinates;
use launcher_domain::version::rules::{Arch, OsName};

use super::*;
use crate::ports::Sha1Hasher;
use crate::testing::{
    FakeDownloader, FakeSha1, InMemoryAssetIndexSource, InMemoryDisk, RecordingProgress,
};

const CLIENT_URL: &str = "https://piston-data.mojang.com/v1/objects/c/client.jar";
const INDEX_URL: &str = "https://piston-meta.mojang.com/v1/packages/i/17.json";
const LIBRARY_URL: &str = "https://libraries.minecraft.net/org/a/1/a-1.jar";
const FABRIC_URL: &str = "https://maven.fabricmc.net/net/fabricmc/loader/1/loader-1.jar";
const CLIENT: &[u8] = b"client jar";
const INDEX: &[u8] = b"{ \"objects\": {} }";
const LIBRARY: &[u8] = b"library";
const FABRIC: &[u8] = b"fabric loader";
const SOUND: &[u8] = b"sound";
const TEXTURE: &[u8] = b"texture!";

fn sha1(content: &[u8]) -> Sha1Hex {
    FakeSha1.sha1(content)
}

fn download(url: &str, content: &[u8]) -> Download {
    Download {
        url: url.to_owned(),
        sha1: sha1(content),
        size: content.len() as u64,
    }
}

fn library(name: &str, url: &str, path: &str, content: Option<&[u8]>) -> Library {
    Library {
        coordinates: MavenCoordinates::parse(name).unwrap(),
        artifact: Some(LibraryArtifact {
            path: RelativePath::parse(path).unwrap(),
            url: url.to_owned(),
            sha1: content.map(sha1),
            size: content.map(|content| content.len() as u64),
        }),
        natives: Vec::new(),
        native_artifacts: std::collections::BTreeMap::new(),
        extract_excludes: Vec::new(),
        rules: Vec::new(),
    }
}

fn version() -> ResolvedVersion {
    ResolvedVersion {
        id: VersionId::parse("26.3").unwrap(),
        main_class: "net.minecraft.client.main.Main".to_owned(),
        java: JavaRequirement::legacy(),
        client: Some(download(CLIENT_URL, CLIENT)),
        client_version: VersionId::parse("26.3").unwrap(),
        asset_index: Some(AssetIndexRef {
            id: "17".to_owned(),
            download: download(INDEX_URL, INDEX),
        }),
        logging: None,
        libraries: vec![
            library("org:a:1", LIBRARY_URL, "org/a/1/a-1.jar", Some(LIBRARY)),
            library(
                "net.fabricmc:loader:1",
                FABRIC_URL,
                "net/fabricmc/loader/1/loader-1.jar",
                None,
            ),
        ],
        arguments: Arguments::empty(),
    }
}

fn objects() -> AssetIndex {
    let object = |content: &[u8]| AssetObject {
        hash: sha1(content),
        size: content.len() as u64,
    };
    AssetIndex {
        objects: vec![object(SOUND), object(TEXTURE)],
        ..AssetIndex::default()
    }
}

fn object_url(content: &[u8]) -> String {
    AssetObject {
        hash: sha1(content),
        size: 0,
    }
    .url()
}

fn environment() -> Environment {
    Environment::new(OsName::Windows, Arch::X86_64)
}

type Install =
    InstallVersion<FakeDownloader<FakeSha1>, InMemoryAssetIndexSource, InMemoryDisk<FakeSha1>>;

struct Setup {
    disk: InMemoryDisk<FakeSha1>,
    install: Install,
}

fn server(disk: &InMemoryDisk<FakeSha1>) -> FakeDownloader<FakeSha1> {
    server_without_checksum(disk).serve(
        &format!("{FABRIC_URL}.sha1"),
        sha1(FABRIC).to_string().as_bytes(),
    )
}

fn server_without_checksum(disk: &InMemoryDisk<FakeSha1>) -> FakeDownloader<FakeSha1> {
    FakeDownloader::new(disk.clone())
        .serve(CLIENT_URL, CLIENT)
        .serve(INDEX_URL, INDEX)
        .serve(LIBRARY_URL, LIBRARY)
        .serve(FABRIC_URL, FABRIC)
        .serve(&object_url(SOUND), SOUND)
        .serve(&object_url(TEXTURE), TEXTURE)
}

fn setup_with(disk: InMemoryDisk<FakeSha1>, downloader: FakeDownloader<FakeSha1>) -> Setup {
    let install = InstallVersion::new(
        downloader,
        InMemoryAssetIndexSource::with_index(objects()),
        disk.clone(),
    );
    Setup { disk, install }
}

fn setup() -> Setup {
    let disk = InMemoryDisk::new(FakeSha1);
    let downloader = server(&disk);
    setup_with(disk, downloader)
}

static VERSION: LazyLock<ResolvedVersion> = LazyLock::new(version);
static ENVIRONMENT: LazyLock<Environment> = LazyLock::new(environment);

fn target(verification: Verification) -> InstallTarget<'static> {
    InstallTarget {
        version: &VERSION,
        environment: &ENVIRONMENT,
        verification,
    }
}

fn quick() -> InstallTarget<'static> {
    target(Verification::Quick)
}

fn full() -> InstallTarget<'static> {
    target(Verification::Full)
}

async fn install(setup: &Setup, target: InstallTarget<'_>) -> Result<InstallReport, InstallError> {
    let progress = RecordingProgress::new();
    setup
        .install
        .install(target, &progress, &CancellationToken::new())
        .await
}

fn path(raw: &str) -> RelativePath {
    RelativePath::parse(raw).unwrap()
}

const LIBRARY_PATH: &str = "shared/libraries/org/a/1/a-1.jar";
const FABRIC_PATH: &str = "shared/libraries/net/fabricmc/loader/1/loader-1.jar";

#[tokio::test]
async fn installs_the_client_libraries_index_and_objects() {
    let setup = setup();

    let report = install(&setup, quick()).await.unwrap();

    assert_eq!(report.downloaded_files, 6);
    assert_eq!(report.skipped_files, 0);
    let mut expected = vec![
        "shared/versions/26.3/26.3.jar".to_owned(),
        LIBRARY_PATH.to_owned(),
        FABRIC_PATH.to_owned(),
        "shared/assets/indexes/17.json".to_owned(),
        format!("shared/assets/objects/{}", object_path(SOUND)),
        format!("shared/assets/objects/{}", object_path(TEXTURE)),
    ];
    expected.sort();
    assert_eq!(setup.disk.paths(), expected);
}

fn object_path(content: &[u8]) -> String {
    launcher_domain::install::layout::object_path(sha1(content))
}

#[tokio::test]
async fn installing_twice_downloads_nothing_the_second_time() {
    let setup = setup();
    install(&setup, quick()).await.unwrap();
    let attempts = setup.install.downloader.attempts().len();

    let report = install(&setup, quick()).await.unwrap();

    assert_eq!(report.downloaded_files, 0);
    assert_eq!(report.skipped_files, 6);
    assert_eq!(setup.install.downloader.attempts().len(), attempts);
}

#[tokio::test]
async fn the_quick_check_downloads_again_a_file_of_the_wrong_size() {
    let setup = setup();
    install(&setup, quick()).await.unwrap();
    setup.disk.write(&path(LIBRARY_PATH), b"truncated");

    let report = install(&setup, quick()).await.unwrap();

    assert_eq!(report.downloaded_files, 1);
    assert_eq!(setup.disk.read(&path(LIBRARY_PATH)).unwrap(), LIBRARY);
}

#[tokio::test]
async fn the_quick_check_trusts_a_damaged_file_of_the_right_size_and_repair_fixes_it() {
    let setup = setup();
    install(&setup, quick()).await.unwrap();
    setup.disk.write(&path(LIBRARY_PATH), b"LIBRARY");

    let quick_report = install(&setup, quick()).await.unwrap();
    let repair_report = install(&setup, full()).await.unwrap();

    assert_eq!(quick_report.downloaded_files, 0);
    // Repair downloads the damaged library and the Fabric jar, whose hash is not on disk.
    assert_eq!(repair_report.downloaded_files, 2);
    assert_eq!(setup.disk.read(&path(LIBRARY_PATH)).unwrap(), LIBRARY);
}

#[tokio::test]
async fn planning_changes_nothing_and_counts_the_bytes() {
    let setup = setup();

    let plan = setup.install.plan(quick()).await.unwrap();

    assert_eq!(plan.pending.len(), 6);
    let known = CLIENT.len() + INDEX.len() + LIBRARY.len() + SOUND.len() + TEXTURE.len();
    assert_eq!(plan.pending_bytes(), known as u64);
    assert_eq!(plan.pending_without_size(), 1);
    assert_eq!(plan.satisfied_bytes(), 0);
    assert_eq!(setup.disk.paths(), Vec::<String>::new());
    assert_eq!(setup.install.downloader.attempts(), Vec::<String>::new());
    assert_eq!(
        setup.install.asset_indexes.requests(),
        ["shared/assets/indexes/17.json"]
    );
}

#[tokio::test]
async fn reports_progress_up_to_the_last_file() {
    let setup = setup();
    let progress = RecordingProgress::new();

    setup
        .install
        .install(quick(), &progress, &CancellationToken::new())
        .await
        .unwrap();

    let events = progress.events();
    let last = events.last().unwrap();
    assert_eq!((last.files_done, last.files_total), (6, 6));
    assert_eq!(last.bytes_done, last.bytes_total + FABRIC.len() as u64);
    assert!(
        events
            .windows(2)
            .all(|pair| pair[0].bytes_done <= pair[1].bytes_done)
    );
}

#[tokio::test]
async fn reports_completion_when_everything_is_already_installed() {
    let setup = setup();
    install(&setup, quick()).await.unwrap();
    let progress = RecordingProgress::new();

    setup
        .install
        .install(quick(), &progress, &CancellationToken::new())
        .await
        .unwrap();

    let events = progress.events();
    assert_eq!(events.len(), 1);
    assert_eq!((events[0].files_done, events[0].files_total), (0, 0));
}

#[tokio::test]
async fn stops_and_names_the_file_that_could_not_be_downloaded() {
    let disk = InMemoryDisk::new(FakeSha1);
    let downloader = server(&disk).fail(LIBRARY_URL, DownloadError::NotFound);
    let setup = setup_with(disk, downloader);

    let result = install(&setup, quick()).await;

    assert_eq!(
        result,
        Err(InstallError::Download {
            path: path(LIBRARY_PATH),
            error: DownloadError::NotFound,
        })
    );
}

#[tokio::test]
async fn refuses_a_fabric_library_without_a_checksum_file() {
    let disk = InMemoryDisk::new(FakeSha1);
    let downloader = server_without_checksum(&disk);
    let setup = setup_with(disk, downloader);

    let result = install(&setup, quick()).await;

    assert_eq!(
        result,
        Err(InstallError::Download {
            path: path(FABRIC_PATH),
            error: DownloadError::ChecksumUnavailable,
        })
    );
    assert_eq!(setup.disk.read(&path(FABRIC_PATH)), None);
}

#[tokio::test]
async fn stops_when_cancelled() {
    let setup = setup();
    let cancel = CancellationToken::new();
    cancel.cancel();

    let result = setup
        .install
        .install(quick(), &RecordingProgress::new(), &cancel)
        .await;

    assert_eq!(result, Err(InstallError::Cancelled));
    assert_eq!(setup.disk.paths(), Vec::<String>::new());
}

#[tokio::test]
async fn reports_an_asset_index_that_cannot_be_read() {
    let disk = InMemoryDisk::new(FakeSha1);
    let install = InstallVersion::new(
        server(&disk),
        InMemoryAssetIndexSource::failing(AssetIndexError::HashMismatch),
        disk.clone(),
    );

    let result = install.plan(quick()).await;

    assert_eq!(
        result,
        Err(InstallError::AssetIndex(AssetIndexError::HashMismatch))
    );
}

#[tokio::test]
async fn installs_with_a_single_download_at_a_time() {
    let mut setup = setup();
    setup.install = setup.install.with_concurrency(NonZeroUsize::MIN);

    let report = install(&setup, quick()).await.unwrap();

    assert_eq!(report.downloaded_files, 6);
}
