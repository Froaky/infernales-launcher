use std::collections::BTreeMap;

use launcher_domain::account::PlayerName;
use launcher_domain::install::assets::{AssetObject, NamedAsset};
use launcher_domain::integrity::Sha1Hex;
use launcher_domain::java_runtime::{
    RuntimeEntry, RuntimeEntryKind, RuntimeListing, RuntimeManifest, RuntimeRelease,
};
use launcher_domain::launch::{DisplayMode, HostPath, JvmArguments, Memory};
use launcher_domain::relative_path::RelativePath;
use launcher_domain::version::VersionId;
use launcher_domain::version::arguments::Arguments;
use launcher_domain::version::details::{AssetIndexRef, Download, JavaRequirement};
use launcher_domain::version::library::{Library, LibraryArtifact, NativeClassifier};
use launcher_domain::version::maven::MavenCoordinates;
use launcher_domain::version::rules::{Arch, OsName};

use super::*;
use crate::ports::Sha1Hasher;
use crate::testing::{
    FakeDownloader, FakeSha1, InMemoryAssetIndexSource, InMemoryDisk, InMemoryJavaRuntimeSource,
    RecordingNativesExtractor, RecordingProgress, RecordingRuntimeFiles,
};

const CLIENT_URL: &str = "https://piston-data.mojang.com/v1/objects/c/client.jar";
const INDEX_URL: &str = "https://launchermeta.mojang.com/v1/packages/i/legacy.json";
const NATIVE_URL: &str = "https://libraries.minecraft.net/org/lwjgl/p/1/p-1-natives-linux.jar";
const JAVA_URL: &str = "https://piston-data.mojang.com/v1/objects/j/java";
const MANIFEST_URL: &str = "https://piston-meta.mojang.com/v1/packages/m/manifest.json";
const CLIENT: &[u8] = b"client";
const INDEX: &[u8] = b"index";
const NATIVE: &[u8] = b"native jar";
const JAVA: &[u8] = b"java";
const SOUND: &[u8] = b"sound";

type Game = LaunchGame<
    FakeDownloader<FakeSha1>,
    InMemoryAssetIndexSource,
    InMemoryDisk<FakeSha1>,
    InMemoryJavaRuntimeSource,
    RecordingRuntimeFiles<FakeSha1>,
    RecordingNativesExtractor,
    InMemoryDisk<FakeSha1>,
>;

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

fn sound() -> AssetObject {
    AssetObject {
        hash: FakeSha1.sha1(SOUND),
        size: SOUND.len() as u64,
    }
}

fn native_library() -> Library {
    Library {
        coordinates: MavenCoordinates::parse("org.lwjgl:p:1").unwrap(),
        artifact: None,
        natives: vec![NativeClassifier {
            os: OsName::Linux,
            classifier: "natives-linux".to_owned(),
        }],
        native_artifacts: BTreeMap::from([(
            "natives-linux".to_owned(),
            LibraryArtifact {
                path: path("org/lwjgl/p/1/p-1-natives-linux.jar"),
                url: NATIVE_URL.to_owned(),
                sha1: Some(FakeSha1.sha1(NATIVE)),
                size: Some(NATIVE.len() as u64),
            },
        )]),
        extract_excludes: vec!["META-INF/".to_owned()],
        rules: Vec::new(),
    }
}

fn version() -> ResolvedVersion {
    ResolvedVersion {
        id: VersionId::parse("1.6.4").unwrap(),
        main_class: "net.minecraft.client.main.Main".to_owned(),
        java: JavaRequirement::legacy(),
        client: Some(download(CLIENT_URL, CLIENT)),
        client_version: VersionId::parse("1.6.4").unwrap(),
        asset_index: Some(AssetIndexRef {
            id: "legacy".to_owned(),
            download: download(INDEX_URL, INDEX),
        }),
        logging: None,
        libraries: vec![native_library()],
        arguments: Arguments::from_legacy(
            "--username ${auth_player_name} --assetsDir ${game_assets}",
        ),
    }
}

fn index(layout: AssetLayout) -> AssetIndex {
    AssetIndex {
        objects: vec![sound()],
        layout,
        named: vec![NamedAsset {
            name: path("sound/step.ogg"),
            object: sound(),
        }],
    }
}

fn runtimes() -> InMemoryJavaRuntimeSource {
    let listing = RuntimeListing {
        releases: vec![RuntimeRelease {
            platform: "linux".to_owned(),
            component: "jre-legacy".to_owned(),
            manifest: Download {
                url: MANIFEST_URL.to_owned(),
                sha1: Sha1Hex::from_bytes([0; 20]),
                size: 1,
            },
        }],
    };
    let manifest = RuntimeManifest {
        entries: vec![RuntimeEntry {
            path: path("bin/java"),
            kind: RuntimeEntryKind::File {
                download: download(JAVA_URL, JAVA),
                is_executable: true,
            },
        }],
    };
    InMemoryJavaRuntimeSource::with_listing(listing).serve(MANIFEST_URL, manifest)
}

fn game(disk: &InMemoryDisk<FakeSha1>, layout: AssetLayout) -> Game {
    let downloader = FakeDownloader::new(disk.clone())
        .serve(CLIENT_URL, CLIENT)
        .serve(INDEX_URL, INDEX)
        .serve(NATIVE_URL, NATIVE)
        .serve(JAVA_URL, JAVA)
        .serve(&sound().url(), SOUND);
    LaunchGame::new(LaunchPorts {
        downloader,
        asset_indexes: InMemoryAssetIndexSource::with_index(index(layout)),
        files: disk.clone(),
        runtimes: runtimes(),
        runtime_files: RecordingRuntimeFiles::new(disk.clone()),
        natives: RecordingNativesExtractor::new(),
        copier: disk.clone(),
    })
}

struct Inputs {
    version: ResolvedVersion,
    linux: Environment,
    account: OfflineAccount,
    folders: GameFolders,
    settings: LaunchSettings,
}

fn inputs() -> Inputs {
    Inputs {
        version: version(),
        linux: Environment::new(OsName::Linux, Arch::X86_64),
        account: OfflineAccount::from_digest(PlayerName::parse("Steve").unwrap(), [7; 16]),
        folders: GameFolders {
            data: HostPath::new("/data", &OsName::Linux),
            game: HostPath::new("/data/instances/Steve/game", &OsName::Linux),
        },
        settings: LaunchSettings {
            memory: Memory::default(),
            jvm_arguments: JvmArguments::default(),
            display: DisplayMode::GameDefault,
            launcher_version: "0.1.0".to_owned(),
        },
    }
}

fn target(inputs: &Inputs) -> LaunchTarget<'_> {
    LaunchTarget {
        version: &inputs.version,
        environment: &inputs.linux,
        account: &inputs.account,
        folders: &inputs.folders,
        settings: &inputs.settings,
        verification: Verification::Quick,
    }
}

async fn prepare(game: &Game, inputs: &Inputs) -> Result<LaunchCommand, LaunchGameError> {
    game.prepare(
        target(inputs),
        &RecordingProgress::new(),
        &CancellationToken::new(),
    )
    .await
}

#[tokio::test]
async fn installs_everything_and_returns_the_command() {
    let disk = InMemoryDisk::new(FakeSha1);
    let game = game(&disk, AssetLayout::Hashed);
    let inputs = inputs();

    let command = prepare(&game, &inputs).await.unwrap();

    assert_eq!(command.program, "/data/shared/runtimes/jre-legacy/bin/java");
    assert_eq!(command.working_directory, "/data/instances/Steve/game");
    assert!(
        command
            .arguments
            .contains(&"/data/shared/assets".to_owned())
    );
    for installed in [
        "shared/versions/1.6.4/1.6.4.jar",
        "shared/runtimes/jre-legacy/bin/java",
        "shared/libraries/org/lwjgl/p/1/p-1-natives-linux.jar",
    ] {
        assert!(disk.read(&path(installed)).is_some(), "{installed}");
    }
    assert_eq!(
        game.ports.runtime_files.operations(),
        ["exec shared/runtimes/jre-legacy/bin/java"]
    );
    assert_eq!(
        game.ports.natives.extractions(),
        [(
            "shared/versions/1.6.4/natives".to_owned(),
            vec!["shared/libraries/org/lwjgl/p/1/p-1-natives-linux.jar".to_owned()]
        )]
    );
}

#[tokio::test]
async fn copies_the_assets_of_a_virtual_index_by_name_once() {
    let disk = InMemoryDisk::new(FakeSha1);
    let game = game(&disk, AssetLayout::Virtual);
    let inputs = inputs();

    let command = prepare(&game, &inputs).await.unwrap();
    let copy = path("shared/assets/virtual/legacy/sound/step.ogg");
    disk.write(&copy, b"kept!");
    prepare(&game, &inputs).await.unwrap();

    assert!(
        command
            .arguments
            .contains(&"/data/shared/assets/virtual/legacy".to_owned())
    );
    assert_eq!(
        disk.read(&copy).unwrap(),
        b"kept!",
        "a valid copy is not redone"
    );
}

#[tokio::test]
async fn refuses_versions_before_1_6_without_downloading() {
    let disk = InMemoryDisk::new(FakeSha1);
    let game = game(&disk, AssetLayout::MapToResources);
    let inputs = inputs();

    let result = prepare(&game, &inputs).await;

    assert_eq!(
        result,
        Err(LaunchGameError::Launch(LaunchError::UnsupportedAssets))
    );
    assert_eq!(game.ports.downloader.attempts(), Vec::<String>::new());
}

#[tokio::test]
async fn previews_without_writing() {
    let disk = InMemoryDisk::new(FakeSha1);
    let game = game(&disk, AssetLayout::Hashed);
    let inputs = inputs();

    let preview = game.preview(target(&inputs)).await.unwrap();

    assert_eq!(preview.version_files.pending.len(), 4);
    assert_eq!(preview.runtime_files.pending.len(), 1);
    assert_eq!(
        preview.command.arguments.last().unwrap(),
        "/data/shared/assets"
    );
    assert_eq!(disk.paths(), Vec::<String>::new());
    assert_eq!(game.ports.natives.extractions(), Vec::new());
}

#[tokio::test]
async fn stops_when_the_natives_cannot_be_unpacked() {
    let disk = InMemoryDisk::new(FakeSha1);
    let broken = NativesError::Unreadable {
        archive: path("shared/libraries/org/lwjgl/p/1/p-1-natives-linux.jar"),
    };
    let game = LaunchGame {
        ports: LaunchPorts {
            natives: RecordingNativesExtractor::failing(broken.clone()),
            ..game(&disk, AssetLayout::Hashed).ports
        },
        concurrency: DEFAULT_CONCURRENCY,
    };
    let inputs = inputs();

    let result = prepare(&game, &inputs).await;

    assert_eq!(result, Err(LaunchGameError::Natives(broken)));
}

#[tokio::test]
async fn announces_each_stage_in_order() {
    let disk = InMemoryDisk::new(FakeSha1);
    let game = game(&disk, AssetLayout::Hashed);
    let inputs = inputs();
    let progress = RecordingProgress::new();

    game.prepare(target(&inputs), &progress, &CancellationToken::new())
        .await
        .unwrap();

    assert_eq!(
        progress.stages(),
        [
            Stage::DownloadingVersion,
            Stage::DownloadingJava,
            Stage::ExtractingNatives
        ]
    );
}

#[tokio::test]
async fn installs_the_files_without_an_account() {
    let disk = InMemoryDisk::new(FakeSha1);
    let game = game(&disk, AssetLayout::Virtual);
    let inputs = inputs();
    let install = InstallTarget {
        version: &inputs.version,
        environment: &inputs.linux,
        verification: Verification::Quick,
    };

    game.install_files(
        install,
        &RecordingProgress::new(),
        &CancellationToken::new(),
    )
    .await
    .unwrap();

    assert!(
        disk.read(&path("shared/runtimes/jre-legacy/bin/java"))
            .is_some()
    );
    assert!(
        disk.read(&path("shared/assets/virtual/legacy/sound/step.ogg"))
            .is_some()
    );
    assert_eq!(game.ports.natives.extractions().len(), 1);
}

#[tokio::test]
async fn refuses_to_install_versions_before_1_6_without_downloading() {
    let disk = InMemoryDisk::new(FakeSha1);
    let game = game(&disk, AssetLayout::MapToResources);
    let inputs = inputs();
    let install = InstallTarget {
        version: &inputs.version,
        environment: &inputs.linux,
        verification: Verification::Quick,
    };

    let result = game
        .install_files(
            install,
            &RecordingProgress::new(),
            &CancellationToken::new(),
        )
        .await;

    assert_eq!(
        result,
        Err(LaunchGameError::Launch(LaunchError::UnsupportedAssets))
    );
    assert_eq!(game.ports.downloader.attempts(), Vec::<String>::new());
}
