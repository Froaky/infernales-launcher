use std::sync::{Mutex, PoisonError};

use launcher_domain::account::PlayerName;
use launcher_domain::instance::{Loader, Timestamp};
use launcher_domain::launch::{LaunchCommand, LaunchError};
use launcher_domain::loader::{LoaderBuild, LoaderKind, LoaderVersion};
use launcher_domain::version::VersionId;
use launcher_domain::version::details::VersionDetails;
use launcher_domain::version::rules::{Arch, OsName};

use super::*;
use crate::loader_profiles::LoaderProfiles;
use crate::ports::{LoaderError, VersionSourceError};
use crate::testing::store_contract::sample_instance;
use crate::testing::{
    FixedWallClock, InMemoryAccountStore, InMemoryGameLogs, InMemoryInstances, InMemoryModLoader,
    InMemoryVersionSource, RecordingProgress, Script, ScriptedGameLauncher,
};

const JAVA: &str = "java";

/// A digest that is always the same: enough for these cases.
struct ZeroMd5;

impl Md5Hasher for ZeroMd5 {
    fn md5(&self, _bytes: &[u8]) -> [u8; 16] {
        [0; 16]
    }
}

/// How the fake preparation ends.
#[derive(Debug, Clone)]
enum Outcome {
    Ready,
    Fails(LaunchGameError),
    CancelsMidway,
}

/// A [`GamePreparation`] that announces the stages and records what it was asked.
struct FakePreparation {
    outcome: Outcome,
    calls: Mutex<Vec<String>>,
}

impl FakePreparation {
    fn new(outcome: Outcome) -> Self {
        Self {
            outcome,
            calls: Mutex::new(Vec::new()),
        }
    }

    fn calls(&self) -> Vec<String> {
        self.calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn run(
        &self,
        call: String,
        progress: &impl ProgressSink,
        cancel: &CancellationToken,
    ) -> Result<(), LaunchGameError> {
        self.calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(call);
        progress.stage(Stage::DownloadingVersion);
        match &self.outcome {
            Outcome::Ready => {}
            Outcome::Fails(error) => return Err(error.clone()),
            Outcome::CancelsMidway => {
                cancel.cancel();
                return Err(LaunchGameError::Install(
                    super::super::InstallError::Cancelled,
                ));
            }
        }
        progress.stage(Stage::DownloadingJava);
        progress.stage(Stage::ExtractingNatives);
        Ok(())
    }
}

impl GamePreparation for FakePreparation {
    fn install_files(
        &self,
        target: InstallTarget<'_>,
        progress: &impl ProgressSink,
        cancel: &CancellationToken,
    ) -> impl Future<Output = Result<(), LaunchGameError>> + Send {
        let call = format!("install {} {:?}", target.version.id, target.verification);
        std::future::ready(self.run(call, progress, cancel))
    }

    fn prepare(
        &self,
        target: LaunchTarget<'_>,
        progress: &impl ProgressSink,
        cancel: &CancellationToken,
    ) -> impl Future<Output = Result<LaunchCommand, LaunchGameError>> + Send {
        let call = format!(
            "prepare {} for {} in {} with {} {:?} {:?}",
            target.version.id,
            target.account.name(),
            target.folders.game.as_str(),
            target.settings.memory.jvm_arguments()[0],
            target.settings.jvm_arguments.as_slice(),
            target.settings.display,
        );
        let command = LaunchCommand::new(JAVA.to_owned(), Vec::new(), "game".to_owned());
        std::future::ready(self.run(call, progress, cancel).map(|()| command))
    }
}

type Subject = PlayInstance<
    InMemoryInstances,
    InMemoryVersionSource,
    InMemoryAccountStore,
    ZeroMd5,
    FixedWallClock,
    InMemoryGameLogs,
    FakePreparation,
    ScriptedGameLauncher,
>;

fn version_1_7_10() -> VersionDetails {
    VersionDetails {
        id: VersionId::parse("1.7.10").unwrap(),
        inherits_from: None,
        main_class: Some("net.minecraft.client.main.Main".to_owned()),
        java: None,
        client: None,
        client_owner: None,
        asset_index: None,
        logging: None,
        libraries: Vec::new(),
        arguments: None,
    }
}

fn subject(outcome: Outcome, launcher: ScriptedGameLauncher) -> Subject {
    let accounts = InMemoryAccountStore::new();
    accounts.save(&PlayerName::parse("Steve").unwrap()).unwrap();
    PlayInstance::new(
        PlayPorts {
            instances: InMemoryInstances::with([sample_instance(1)]),
            versions: InMemoryVersionSource::with_versions([version_1_7_10()]),
            accounts,
            hasher: ZeroMd5,
            clock: FixedWallClock::at(1_800_000_000),
            logs: InMemoryGameLogs::new(),
        },
        FakePreparation::new(outcome),
        launcher,
        Host {
            data: HostPath::new("/data", &OsName::Linux),
            environment: Environment::new(OsName::Linux, Arch::X86_64),
            launcher_version: "0.1.0".to_owned(),
            home: Some("/home/ana".to_owned()),
        },
    )
}

fn java_waiting() -> ScriptedGameLauncher {
    ScriptedGameLauncher::new().program(JAVA, Script::waiting())
}

fn id() -> InstanceId {
    InstanceId::from_bits(1)
}

#[tokio::test]
async fn starts_the_game_of_the_instance_and_records_the_play() {
    let play = subject(Outcome::Ready, java_waiting());
    let progress = RecordingProgress::new();

    let game = play.play(&id(), &progress, &CancellationToken::new()).await;

    assert!(game.is_ok());
    assert_eq!(
        play.preparation.calls(),
        [concat!(
            "prepare 1.7.10 for Steve in /data/instances/0000000000000001/game with -Xmx3072M ",
            r#"["-XX:+UseG1GC", "-Dname=a b"] Window(Resolution { width: 1280, height: 720 })"#
        )]
    );
    assert_eq!(
        progress.stages(),
        [
            Stage::DownloadingVersion,
            Stage::DownloadingJava,
            Stage::ExtractingNatives,
            Stage::Starting
        ]
    );
    assert_eq!(play.launcher.started().len(), 1);
    assert_eq!(
        play.ports.instances.get(&id()).unwrap().last_played,
        Some(Timestamp::from_unix_seconds(1_800_000_000))
    );
}

#[tokio::test]
async fn refuses_to_play_without_an_account_before_anything_else() {
    let mut play = subject(Outcome::Ready, java_waiting());
    play.ports.accounts = InMemoryAccountStore::new();

    let result = play
        .play(&id(), &RecordingProgress::new(), &CancellationToken::new())
        .await;

    assert_eq!(result.err(), Some(PlayError::AccountMissing));
    assert_eq!(play.preparation.calls(), Vec::<String>::new());
}

#[tokio::test]
async fn reports_an_unknown_instance() {
    let play = subject(Outcome::Ready, java_waiting());
    let unknown = InstanceId::from_bits(2);

    let result = play
        .play(
            &unknown,
            &RecordingProgress::new(),
            &CancellationToken::new(),
        )
        .await;

    assert_eq!(
        result.err(),
        Some(PlayError::Instance(InstanceStoreError::NotFound))
    );
}

#[tokio::test]
async fn reports_a_cancellation_during_the_preparation_as_cancelled() {
    let play = subject(Outcome::CancelsMidway, java_waiting());

    let result = play
        .play(&id(), &RecordingProgress::new(), &CancellationToken::new())
        .await;

    assert_eq!(result.err(), Some(PlayError::Cancelled));
    assert_eq!(play.launcher.started(), Vec::<LaunchCommand>::new());
}

#[tokio::test]
async fn does_not_start_the_game_when_cancelled_right_after_the_preparation() {
    let play = subject(Outcome::Ready, java_waiting());
    let cancel = CancellationToken::new();
    cancel.cancel();

    let result = play.play(&id(), &RecordingProgress::new(), &cancel).await;

    assert_eq!(result.err(), Some(PlayError::Cancelled));
    assert_eq!(play.launcher.started(), Vec::<LaunchCommand>::new());
    assert_eq!(play.ports.instances.get(&id()).unwrap().last_played, None);
}

#[tokio::test]
async fn reports_a_failed_preparation() {
    let error = LaunchGameError::Launch(LaunchError::UnsupportedAssets);
    let play = subject(Outcome::Fails(error.clone()), java_waiting());

    let result = play
        .play(&id(), &RecordingProgress::new(), &CancellationToken::new())
        .await;

    assert_eq!(result.err(), Some(PlayError::Launch(error)));
}

#[tokio::test]
async fn reports_a_game_that_cannot_start_without_recording_the_play() {
    let play = subject(Outcome::Ready, ScriptedGameLauncher::new());

    let result = play
        .play(&id(), &RecordingProgress::new(), &CancellationToken::new())
        .await;

    assert_eq!(
        result.err(),
        Some(PlayError::Process(ProcessError::ExecutableMissing))
    );
    assert_eq!(play.ports.instances.get(&id()).unwrap().last_played, None);
}

#[tokio::test]
async fn installs_an_instance_without_an_account_or_a_process() {
    let mut play = subject(Outcome::Ready, java_waiting());
    play.ports.accounts = InMemoryAccountStore::new();

    let result = play
        .install(&id(), &RecordingProgress::new(), &CancellationToken::new())
        .await;

    assert_eq!(result, Ok(()));
    assert_eq!(play.preparation.calls(), ["install 1.7.10 Quick"]);
    assert_eq!(play.launcher.started(), Vec::<LaunchCommand>::new());
}

#[tokio::test]
async fn reports_a_cancelled_installation_as_cancelled() {
    let play = subject(Outcome::CancelsMidway, java_waiting());

    let result = play
        .install(&id(), &RecordingProgress::new(), &CancellationToken::new())
        .await;

    assert_eq!(result, Err(PlayError::Cancelled));
}

#[tokio::test]
async fn repairs_by_checking_every_hash_without_an_account_or_a_process() {
    let mut play = subject(Outcome::Ready, java_waiting());
    play.ports.accounts = InMemoryAccountStore::new();
    let progress = RecordingProgress::new();

    let result = play
        .repair(&id(), &progress, &CancellationToken::new())
        .await;

    assert_eq!(result, Ok(()));
    assert_eq!(play.preparation.calls(), ["install 1.7.10 Full"]);
    assert_eq!(play.launcher.started().len(), 0);
}

#[tokio::test]
async fn reports_a_cancelled_repair_as_cancelled() {
    let play = subject(Outcome::CancelsMidway, java_waiting());

    let result = play
        .repair(&id(), &RecordingProgress::new(), &CancellationToken::new())
        .await;

    assert_eq!(result, Err(PlayError::Cancelled));
}

#[tokio::test]
async fn writes_a_log_file_of_the_play_named_after_its_start() {
    let play = subject(Outcome::Ready, java_waiting());

    let game = play
        .play(&id(), &RecordingProgress::new(), &CancellationToken::new())
        .await;

    assert!(game.is_ok());
    let files = play.ports.logs.files(&id());
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].0, "infernales-2027-01-15_08-00-00.log");
    assert_eq!(
        files[0].1,
        [
            "Infernales 0.1.0 - Minecraft 1.7.10",
            "Memory 3072 MB, extra JVM arguments: -XX:+UseG1GC -Dname=a b"
        ]
    );
}

#[tokio::test]
async fn plays_even_when_the_log_file_cannot_be_created() {
    let play = subject(Outcome::Ready, java_waiting());
    play.ports.logs.fail_writes_from_now_on();

    let game = play
        .play(&id(), &RecordingProgress::new(), &CancellationToken::new())
        .await;

    assert!(game.is_ok());
    assert_eq!(play.launcher.started().len(), 1);
}

type FabricSubject = PlayInstance<
    InMemoryInstances,
    LoaderProfiles<InMemoryModLoader, InMemoryVersionSource>,
    InMemoryAccountStore,
    ZeroMd5,
    FixedWallClock,
    InMemoryGameLogs,
    FakePreparation,
    ScriptedGameLauncher,
>;

fn fabric_loader() -> Loader {
    Loader::Fabric {
        loader_version: LoaderVersion::parse("0.20.1").unwrap(),
    }
}

fn fabric_subject(loader_down: bool) -> FabricSubject {
    let accounts = InMemoryAccountStore::new();
    accounts.save(&PlayerName::parse("Steve").unwrap()).unwrap();
    let service = if loader_down {
        InMemoryModLoader::failing(LoaderKind::Fabric, LoaderError::Unreachable)
    } else {
        InMemoryModLoader::new(
            LoaderKind::Fabric,
            vec![VersionId::parse("1.7.10").unwrap()],
            vec![LoaderBuild {
                version: LoaderVersion::parse("0.20.1").unwrap(),
                is_stable: true,
            }],
        )
    };
    let instance = Instance {
        loader: fabric_loader(),
        ..sample_instance(1)
    };
    PlayInstance::new(
        PlayPorts {
            instances: InMemoryInstances::with([instance]),
            versions: LoaderProfiles::new(
                service,
                InMemoryVersionSource::with_versions([version_1_7_10()]),
            ),
            accounts,
            hasher: ZeroMd5,
            clock: FixedWallClock::at(1_800_000_000),
            logs: InMemoryGameLogs::new(),
        },
        FakePreparation::new(Outcome::Ready),
        java_waiting(),
        Host {
            data: HostPath::new("/data", &OsName::Linux),
            environment: Environment::new(OsName::Linux, Arch::X86_64),
            launcher_version: "0.1.0".to_owned(),
            home: None,
        },
    )
}

#[tokio::test]
async fn plays_the_loader_profile_of_a_fabric_instance() {
    let play = fabric_subject(false);

    let game = play
        .play(&id(), &RecordingProgress::new(), &CancellationToken::new())
        .await;

    assert!(game.is_ok());
    let calls = play.preparation.calls();
    assert!(
        calls[0].starts_with("prepare fabric-loader-0.20.1-1.7.10 for Steve"),
        "{calls:?}"
    );
}

#[tokio::test]
async fn installs_and_repairs_the_profile_and_its_libraries_not_only_the_game() {
    let play = fabric_subject(false);

    let installed = play
        .install(&id(), &RecordingProgress::new(), &CancellationToken::new())
        .await;
    let repaired = play
        .repair(&id(), &RecordingProgress::new(), &CancellationToken::new())
        .await;

    assert_eq!((installed, repaired), (Ok(()), Ok(())));
    assert_eq!(
        play.preparation.calls(),
        [
            "install fabric-loader-0.20.1-1.7.10 Quick",
            "install fabric-loader-0.20.1-1.7.10 Full"
        ]
    );
}

#[tokio::test]
async fn reports_a_loader_service_that_cannot_be_reached_before_installing_anything() {
    let play = fabric_subject(true);

    let result = play
        .install(&id(), &RecordingProgress::new(), &CancellationToken::new())
        .await;

    assert_eq!(
        result,
        Err(PlayError::Version(ResolveError::Source(
            VersionSourceError::Unreachable
        )))
    );
    assert_eq!(play.preparation.calls(), Vec::<String>::new());
}

#[tokio::test]
async fn a_vanilla_instance_never_asks_the_loader_service() {
    let accounts = InMemoryAccountStore::new();
    accounts.save(&PlayerName::parse("Steve").unwrap()).unwrap();
    let down = InMemoryModLoader::failing(LoaderKind::Fabric, LoaderError::Unreachable);
    let play: FabricSubject = PlayInstance::new(
        PlayPorts {
            instances: InMemoryInstances::with([sample_instance(1)]),
            versions: LoaderProfiles::new(
                down,
                InMemoryVersionSource::with_versions([version_1_7_10()]),
            ),
            accounts,
            hasher: ZeroMd5,
            clock: FixedWallClock::at(1_800_000_000),
            logs: InMemoryGameLogs::new(),
        },
        FakePreparation::new(Outcome::Ready),
        java_waiting(),
        Host {
            data: HostPath::new("/data", &OsName::Linux),
            environment: Environment::new(OsName::Linux, Arch::X86_64),
            launcher_version: "0.1.0".to_owned(),
            home: None,
        },
    );

    let result = play
        .install(&id(), &RecordingProgress::new(), &CancellationToken::new())
        .await;

    assert_eq!(result, Ok(()));
}

#[tokio::test]
async fn names_the_fabric_build_in_the_first_line_of_the_log_file() {
    let play = fabric_subject(false);

    let game = play
        .play(&id(), &RecordingProgress::new(), &CancellationToken::new())
        .await;

    assert!(game.is_ok());
    let files = play.ports.logs.files(&id());
    assert_eq!(
        files[0].1[0],
        "Infernales 0.1.0 - Minecraft 1.7.10 with Fabric Loader 0.20.1"
    );
}
