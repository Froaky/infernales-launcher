//! Command-line entry point of Infernales.
//!
//! This is a composition root: it builds the real adapters, injects them into the use cases and
//! prints the result. It contains no business rules.

mod args;
mod install;
mod mods;
mod mods_args;
mod mods_print;
mod play;
mod progress_printer;
mod version_sources;

use std::process::ExitCode;

use args::Command;
use launcher_app::usecases::{ListVersions, ResolveVersion};
use launcher_domain::network::AllowedHosts;
use launcher_domain::version::details::ResolvedVersion;
use launcher_domain::version::rules::{Arch, Environment, OsName};
use launcher_domain::version::{VersionId, VersionKind};
use launcher_infra::http::default_client;
use launcher_infra::mojang::MojangVersionCatalog;
use launcher_infra::transport::ReqwestTransport;

const HELP: &str = "\
Infernales command-line interface

USAGE:
    infernales-cli <COMMAND>

COMMANDS:
    versions [--all]    List the available Minecraft versions (releases only by default)
    version <ID>        Resolve a Minecraft version and summarise it for this system
                        (also a Fabric profile, such as fabric-loader-0.20.1-1.20.1)
    install <ID>        Download every file of a Minecraft version, verified (also a Fabric
                        profile: its libraries and the game it builds on)
        --dir <PATH>        Data folder (default: the system's application data folder)
        --dry-run           Only show how many files and bytes would be downloaded
        --repair            Check the hash of every file and download the damaged ones
        --concurrency <N>   Most downloads at once (default: 8)
    play --user <NAME> --version <ID>
                        Install what is missing and start the game without a Microsoft
                        account, showing its output (Ctrl+C ends the game). Plays the
                        instance named after the version, creating it the first time, and
                        remembers <NAME> as the chosen account
        --dir <PATH>        Data folder (default: INFERNALES_DATA_DIR, or the system's
                            application data folder)
        --memory <MB>       Maximum memory of the instance (default: 2048)
        --loader <NAME>     vanilla (default) or fabric. Fabric plays the instance named
                            <version>-fabric, created the first time with the newest stable
                            build of Fabric Loader for that version
        --print-command     Install, then show the command instead of starting the game
        --dry-run           Only show what would be downloaded and the command
    mods <SUBCOMMAND>   Mods of an instance (Fabric), from Modrinth. Every subcommand but
                        `recipes` takes --instance <id or name> and --dir <PATH>
        search <TEXT> [--sort relevance|downloads|follows|newest|updated]
                          [--limit N] [--offset N]
                            Find mods that work with the instance
        plan <PROJECT>... | --recipe <ID>
                            Show what would be installed, with dependencies and why
        install <PROJECT>... | --recipe <ID> [--dry-run]
                            Show the plan, then install it verified (Ctrl+C cancels)
        update [<PROJECT>...] [--dry-run]
                            Install the newest compatible versions
        list                The mods Infernales installed, and the jars put there by hand
        remove <PROJECT>... [--orphans]
                            Remove mods; refused while others still need them
        recipes             List the recipes and their mods
    help                Show this message
    --version           Show the version of this program
";

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    match args::parse(std::env::args().skip(1)) {
        Ok(Command::Help) => {
            print!("{HELP}");
            ExitCode::SUCCESS
        }
        Ok(Command::Version) => {
            println!("infernales-cli {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Ok(Command::Versions { all }) => list_versions(all).await,
        Ok(Command::ShowVersion { id }) => show_version(&id).await,
        Ok(Command::Install(command)) => install::run(&command).await,
        Ok(Command::Play(command)) => play::run(&command).await,
        Ok(Command::Mods(command)) => mods::run(&command).await,
        Err(error) => {
            eprintln!("error: {}\n\n{HELP}", error.0);
            ExitCode::from(2)
        }
    }
}

async fn list_versions(all: bool) -> ExitCode {
    let Ok(client) = default_client() else {
        eprintln!("error: the HTTP client could not be initialised");
        return ExitCode::FAILURE;
    };
    let catalog = MojangVersionCatalog::new(client, AllowedHosts::official());
    let kinds: &[VersionKind] = if all {
        &[
            VersionKind::Release,
            VersionKind::Snapshot,
            VersionKind::OldBeta,
            VersionKind::OldAlpha,
        ]
    } else {
        &[VersionKind::Release]
    };

    match ListVersions::new(catalog).execute(kinds).await {
        Ok(versions) => {
            for version in versions {
                println!("{}", version.id);
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn show_version(id: &VersionId) -> ExitCode {
    let Ok(client) = default_client() else {
        eprintln!("error: the HTTP client could not be initialised");
        return ExitCode::FAILURE;
    };
    let source =
        version_sources::version_source(ReqwestTransport::new(client), AllowedHosts::official());

    match ResolveVersion::new(source).execute(id).await {
        Ok(version) => {
            print_summary(&version, &current_environment());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The system this program runs on. The system version is unknown, so rules that need it
/// do not apply.
fn current_environment() -> Environment {
    Environment::new(
        OsName::from_rust_target(std::env::consts::OS),
        Arch::from_name(std::env::consts::ARCH),
    )
}

fn print_summary(version: &ResolvedVersion, environment: &Environment) {
    let asset_index = version
        .asset_index
        .as_ref()
        .map_or("none", |index| index.id.as_str());
    println!("version      {}", version.id);
    println!("main class   {}", version.main_class);
    println!(
        "java         {} ({})",
        version.java.major_version, version.java.component
    );
    println!(
        "libraries    {} for {} {}",
        version.libraries_for(environment).count(),
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    println!("asset index  {asset_index}");
}
