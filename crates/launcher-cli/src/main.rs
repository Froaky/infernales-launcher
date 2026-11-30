//! Command-line entry point of Infernales.
//!
//! This is a composition root: it builds the real adapters, injects them into the use cases and
//! prints the result. It contains no business rules.

mod args;

use std::process::ExitCode;

use args::Command;
use launcher_app::usecases::ListVersions;
use launcher_domain::network::AllowedHosts;
use launcher_domain::version::VersionKind;
use launcher_infra::http::default_client;
use launcher_infra::mojang::MojangVersionCatalog;

const HELP: &str = "\
Infernales command-line interface

USAGE:
    infernales-cli <COMMAND>

COMMANDS:
    versions [--all]    List the available Minecraft versions (releases only by default)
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
