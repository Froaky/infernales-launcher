//! The `play` command: builds the real adapters, prepares the game and runs it, printing its
//! output as it comes. No rules live here.
//!
//! It plays the instance named after the version (created the first time, adopting the game
//! folder of earlier versions of this command), and remembers `--user` as the chosen account.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use launcher_app::accounts::offline_account;
use launcher_app::cancellation::CancellationToken;
use launcher_app::ports::{GameEvent, GameLauncher, GameProcess, InstanceRepository, OutputStream};
use launcher_app::progress::ThrottledProgress;
use launcher_app::retry::{RetryPolicy, RetryingDownloader};
use launcher_app::usecases::{
    Host, LaunchGame, LaunchPorts, LaunchPreview, LaunchTarget, PlayInstance, PlayPorts,
    ResolveLoader, ResolveVersion, RunningGame, SelectAccount, Verification, VersionInstance,
    VersionInstancePorts,
};
use launcher_domain::account::OfflineAccount;
use launcher_domain::install::layout;
use launcher_domain::instance::Instance;
use launcher_domain::launch::{GameFolders, HostPath, LaunchCommand, LaunchSettings};
use launcher_domain::loader::LoaderWish;
use launcher_domain::network::AllowedHosts;
use launcher_infra::account_store::JsonAccountStore;
use launcher_infra::app_paths::{AppPaths, home_folder};
use launcher_infra::download::HttpDownloader;
use launcher_infra::files::LocalFiles;
use launcher_infra::game_logs::FileGameLogStore;
use launcher_infra::hash::RustCryptoMd5;
use launcher_infra::http::client_for;
use launcher_infra::instance_store::JsonInstanceRepository;
use launcher_infra::mojang::{MojangAssetIndexSource, MojangJavaRuntimeSource};
use launcher_infra::natives::ZipNativesExtractor;
use launcher_infra::process::TokioGameLauncher;
use launcher_infra::time::{RandomInstanceIds, SystemClock, SystemWallClock, TokioSleeper};
use launcher_infra::transport::ReqwestTransport;

use crate::args::{PlayAction, PlayCommand};
use crate::progress_printer::{TextProgress, megabytes};
use crate::version_sources::{RealFabric, RealVersionSource, fabric, version_source};

type RealLaunch = LaunchGame<
    RetryingDownloader<HttpDownloader<ReqwestTransport>, TokioSleeper>,
    MojangAssetIndexSource<ReqwestTransport>,
    LocalFiles,
    MojangJavaRuntimeSource<ReqwestTransport>,
    LocalFiles,
    ZipNativesExtractor,
    LocalFiles,
>;

/// Runs `play` and turns the outcome into an exit code.
pub async fn run(command: &PlayCommand) -> ExitCode {
    match play(command).await {
        Ok(code) => code,
        Err(error) => {
            eprintln!("\nerror: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn play(command: &PlayCommand) -> Result<ExitCode, Box<dyn Error>> {
    let data = data_folder(command)?;
    let host = host_of(&data)?;
    let allowed = AllowedHosts::official();
    let transport = ReqwestTransport::new(client_for(&allowed)?);
    let repository = JsonInstanceRepository::new(&data);
    let loaders = fabric(transport.clone(), allowed.clone());
    let instance = implicit_instance(&repository, command, &loaders).await?;
    let launch = build(transport.clone(), allowed.clone(), &data);
    let source = version_source(transport, allowed);
    println!("instance     {} ({})", instance.name.as_str(), instance.id);
    println!("data folder  {}", data.display());
    if command.action != PlayAction::Launch {
        let shown = Shown {
            host: &host,
            instance: &instance,
            command,
        };
        return show(&launch, &source, shown).await;
    }
    SelectAccount::new(JsonAccountStore::new(&data), RustCryptoMd5)
        .execute(command.user.clone())?;
    let ports = PlayPorts {
        instances: &repository,
        versions: source,
        accounts: JsonAccountStore::new(&data),
        hasher: RustCryptoMd5,
        clock: SystemWallClock,
        logs: FileGameLogStore::new(&data),
    };
    let play = PlayInstance::new(ports, launch, TokioGameLauncher, host);
    follow(start(&play, &instance).await?).await
}

/// Installs what the instance lacks and starts its game. Ctrl+C while files download stops the
/// installation instead of the whole program.
async fn start<R, G>(
    play: &PlayInstance<
        R,
        RealVersionSource,
        JsonAccountStore,
        RustCryptoMd5,
        SystemWallClock,
        FileGameLogStore,
        RealLaunch,
        G,
    >,
    instance: &Instance,
) -> Result<RunningGame<G::Process>, Box<dyn Error>>
where
    R: InstanceRepository,
    G: GameLauncher,
{
    let progress = ThrottledProgress::new(TextProgress, SystemClock::new());
    let cancel = CancellationToken::new();
    let preparing = play.play(&instance.id, &progress, &cancel);
    tokio::pin!(preparing);
    Ok(tokio::select! {
        game = &mut preparing => game?,
        _ = tokio::signal::ctrl_c() => {
            cancel.cancel();
            preparing.await?
        }
    })
}

/// Where this program runs: the data folder, the system and the version of the launcher.
fn host_of(data: &Path) -> Result<Host, Box<dyn Error>> {
    let environment = crate::current_environment();
    Ok(Host {
        data: HostPath::new(unicode(data)?, &environment.os),
        environment,
        launcher_version: env!("CARGO_PKG_VERSION").to_owned(),
        home: home_folder(),
    })
}

/// The instance named after the version and the loader: created when missing, except for
/// `--dry-run`, which writes nothing and shows a new instance that is not saved. The loader
/// service is asked only when there is no instance yet.
async fn implicit_instance(
    repository: &JsonInstanceRepository,
    command: &PlayCommand,
    loaders: &RealFabric,
) -> Result<Instance, Box<dyn Error>> {
    let instances = VersionInstance::new(VersionInstancePorts {
        instances: repository,
        ids: RandomInstanceIds::new(),
        clock: SystemWallClock,
        legacy: repository,
    });
    let loader = match instances.find(&command.id, command.loader)? {
        Some(existing) => existing.loader,
        None => {
            ResolveLoader::new(loaders)
                .execute(&command.id, LoaderWish::Specific(command.loader))
                .await?
        }
    };
    Ok(match command.action {
        PlayAction::DryRun => instances.find_or_preview(&command.id, &loader, command.memory)?,
        PlayAction::Launch | PlayAction::PrintCommand => {
            instances.find_or_create(&command.id, &loader, command.memory)?
        }
    })
}

/// What `--dry-run` and `--print-command` show.
#[derive(Clone, Copy)]
struct Shown<'a> {
    host: &'a Host,
    instance: &'a Instance,
    command: &'a PlayCommand,
}

/// `--dry-run` and `--print-command`: shows the plan, and for the latter installs what is
/// missing and shows the command without starting it. The account is not remembered.
async fn show(
    launch: &RealLaunch,
    source: &RealVersionSource,
    shown: Shown<'_>,
) -> Result<ExitCode, Box<dyn Error>> {
    let Shown {
        host,
        instance,
        command,
    } = shown;
    let version = ResolveVersion::new(source)
        .execute(&instance.launch_version())
        .await?;
    let (folders, account, settings) = launch_parts(shown)?;
    let target = LaunchTarget {
        version: &version,
        environment: &host.environment,
        account: &account,
        folders: &folders,
        settings: &settings,
        verification: Verification::Quick,
    };
    println!(
        "version      {} (Java {})",
        version.id, version.java.component
    );
    print_plan(&launch.preview(target).await?);
    if command.action == PlayAction::PrintCommand {
        let progress = ThrottledProgress::new(TextProgress, SystemClock::new());
        let prepared = launch
            .prepare(target, &progress, &CancellationToken::new())
            .await?;
        print_command(&prepared);
    }
    Ok(ExitCode::SUCCESS)
}

/// The game folder of the instance, the account of `--user` and the instance's memory.
fn launch_parts(
    shown: Shown<'_>,
) -> Result<(GameFolders, OfflineAccount, LaunchSettings), Box<dyn Error>> {
    let folders = GameFolders {
        data: shown.host.data.clone(),
        game: shown
            .host
            .data
            .join(&layout::instance_game(shown.instance.id.as_str())?),
    };
    let account = offline_account(shown.command.user.clone(), &RustCryptoMd5);
    let settings = LaunchSettings {
        memory: shown.instance.memory,
        jvm_arguments: shown.instance.jvm_arguments.clone(),
        display: shown.instance.display,
        launcher_version: shown.host.launcher_version.clone(),
    };
    Ok((folders, account, settings))
}

/// The data folder as an absolute path, since the game runs in another folder.
fn data_folder(command: &PlayCommand) -> Result<PathBuf, Box<dyn Error>> {
    let paths = match &command.dir {
        Some(dir) => AppPaths::at(dir),
        None => AppPaths::from_environment()?,
    };
    Ok(std::path::absolute(paths.data_dir())?)
}

fn unicode(path: &Path) -> Result<&str, Box<dyn Error>> {
    Ok(path
        .to_str()
        .ok_or("the data folder must be valid Unicode")?)
}

fn build(transport: ReqwestTransport, allowed: AllowedHosts, root: &Path) -> RealLaunch {
    let downloader = RetryingDownloader::new(
        HttpDownloader::new(transport.clone(), allowed.clone(), root),
        TokioSleeper,
        RetryPolicy::default(),
    );
    LaunchGame::new(LaunchPorts {
        downloader,
        asset_indexes: MojangAssetIndexSource::new(transport.clone(), allowed.clone(), root),
        files: LocalFiles::new(root),
        runtimes: MojangJavaRuntimeSource::with_transport(transport, allowed),
        runtime_files: LocalFiles::new(root),
        natives: ZipNativesExtractor::new(root),
        copier: LocalFiles::new(root),
    })
}

/// Prints the output of the game until it exits. Ctrl+C ends the game too: it has no console
/// of its own, so it would not receive the signal.
async fn follow<P: GameProcess>(mut game: RunningGame<P>) -> Result<ExitCode, Box<dyn Error>> {
    println!("started");
    loop {
        let event = tokio::select! {
            event = game.next_event() => event?,
            _ = tokio::signal::ctrl_c() => {
                game.kill().await?;
                continue;
            }
        };
        match event {
            GameEvent::Output(line) if line.stream == OutputStream::Stderr => {
                eprintln!("{}", line.text);
            }
            GameEvent::Output(line) => println!("{}", line.text),
            GameEvent::Exited(status) => {
                let code = status
                    .code
                    .map_or("none".to_owned(), |code| code.to_string());
                println!("exited       code {code}");
                return Ok(if status.code == Some(0) {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                });
            }
        }
    }
}

fn print_plan(preview: &LaunchPreview) {
    println!(
        "to download  version {} files, {}; Java {} files, {}",
        preview.version_files.pending.len(),
        megabytes(preview.version_files.pending_bytes()),
        preview.runtime_files.pending.len(),
        megabytes(preview.runtime_files.pending_bytes())
    );
    println!(
        "already here version {} files, {}; Java {} files, {}",
        preview.version_files.satisfied.len(),
        megabytes(preview.version_files.satisfied_bytes()),
        preview.runtime_files.satisfied.len(),
        megabytes(preview.runtime_files.satisfied_bytes())
    );
    print_command(&preview.command);
}

/// One argument per line, with the access token hidden.
fn print_command(command: &LaunchCommand) {
    println!("command      (in {})", command.working_directory);
    println!("  {}", command.program);
    for argument in command.printable_arguments() {
        println!("  {argument}");
    }
}
