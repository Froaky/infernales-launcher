//! The `play` command: builds the real adapters, prepares the game and runs it, printing its
//! output as it comes. No rules live here.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use launcher_app::accounts::offline_account;
use launcher_app::cancellation::CancellationToken;
use launcher_app::ports::{GameEvent, OutputStream};
use launcher_app::progress::ThrottledProgress;
use launcher_app::retry::{RetryPolicy, RetryingDownloader};
use launcher_app::usecases::{
    LaunchGame, LaunchPorts, LaunchPreview, LaunchTarget, ResolveVersion, Verification, start_game,
};
use launcher_domain::install::layout;
use launcher_domain::launch::{GameFolders, HostPath, LaunchCommand, LaunchSettings};
use launcher_domain::network::AllowedHosts;
use launcher_domain::version::rules::OsName;
use launcher_infra::app_paths::AppPaths;
use launcher_infra::download::HttpDownloader;
use launcher_infra::files::{LocalFiles, resolve};
use launcher_infra::hash::{RustCryptoMd5, RustCryptoSha1};
use launcher_infra::http::client_for;
use launcher_infra::mojang::{
    MojangAssetIndexSource, MojangJavaRuntimeSource, MojangVersionSource,
};
use launcher_infra::natives::ZipNativesExtractor;
use launcher_infra::process::TokioGameLauncher;
use launcher_infra::time::{SystemClock, TokioSleeper};
use launcher_infra::transport::ReqwestTransport;

use crate::args::{PlayAction, PlayCommand};
use crate::progress_printer::{TextProgress, megabytes};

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
    let environment = crate::current_environment();
    let allowed = AllowedHosts::official();
    let transport = ReqwestTransport::new(client_for(&allowed)?);
    let source =
        MojangVersionSource::with_transport(transport.clone(), allowed.clone(), RustCryptoSha1);
    let version = ResolveVersion::new(source).execute(&command.id).await?;
    let folders = game_folders(&data, command, &environment.os)?;
    let account = offline_account(command.user.clone(), &RustCryptoMd5);
    let settings = LaunchSettings {
        memory: command.memory,
        resolution: None,
        launcher_version: env!("CARGO_PKG_VERSION").to_owned(),
    };
    let target = LaunchTarget {
        version: &version,
        environment: &environment,
        account: &account,
        folders: &folders,
        settings: &settings,
        verification: Verification::Quick,
    };
    let launch = build(transport, allowed, &data);
    println!(
        "version      {} (Java {})",
        version.id, version.java.component
    );
    println!("data folder  {}", data.display());
    println!("game folder  {}", folders.game.as_str());
    run_action(&launch, target, command.action).await
}

/// Shows the plan, then prepares and starts the game as far as `action` asks.
async fn run_action(
    launch: &RealLaunch,
    target: LaunchTarget<'_>,
    action: PlayAction,
) -> Result<ExitCode, Box<dyn Error>> {
    print_plan(&launch.preview(target).await?);
    if action == PlayAction::DryRun {
        return Ok(ExitCode::SUCCESS);
    }
    let progress = ThrottledProgress::new(TextProgress, SystemClock::new());
    let launch_command = launch
        .prepare(target, &progress, &CancellationToken::new())
        .await?;
    if action == PlayAction::PrintCommand {
        print_command(&launch_command);
        return Ok(ExitCode::SUCCESS);
    }
    follow(&launch_command).await
}

/// The data folder as an absolute path, since the game runs in another folder.
fn data_folder(command: &PlayCommand) -> Result<PathBuf, Box<dyn Error>> {
    let paths = match &command.dir {
        Some(dir) => AppPaths::at(dir),
        None => AppPaths::from_environment()?,
    };
    Ok(std::path::absolute(paths.data_dir())?)
}

/// The data folder and `instances/<version>/game`, one game folder per version until
/// instances have their own management.
fn game_folders(
    data: &Path,
    command: &PlayCommand,
    os: &OsName,
) -> Result<GameFolders, Box<dyn Error>> {
    let text = data
        .to_str()
        .ok_or("the data folder must be valid Unicode")?;
    let game = resolve(data, &layout::instance_game(command.id.as_str())?);
    let game = game
        .to_str()
        .ok_or("the game folder must be valid Unicode")?;
    Ok(GameFolders {
        data: HostPath::new(text, os),
        game: HostPath::new(game, os),
    })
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

/// Starts the game and prints its output until it exits. Ctrl+C ends the game too: it has no
/// console of its own, so it would not receive the signal.
async fn follow(command: &LaunchCommand) -> Result<ExitCode, Box<dyn Error>> {
    let mut game = start_game(&TokioGameLauncher, command)?;
    println!("started      {}", command.program);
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
