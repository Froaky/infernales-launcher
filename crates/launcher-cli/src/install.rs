//! The `install` command: builds the real adapters, runs the install use case and prints the
//! outcome. No rules live here.

use std::error::Error;
use std::path::Path;
use std::process::ExitCode;

use launcher_app::cancellation::CancellationToken;
use launcher_app::progress::ThrottledProgress;
use launcher_app::retry::{RetryPolicy, RetryingDownloader};
use launcher_app::usecases::{
    InstallReport, InstallTarget, InstallVersion, InstallationPlan, ResolveVersion,
};
use launcher_domain::network::AllowedHosts;
use launcher_domain::version::VersionId;
use launcher_domain::version::details::ResolvedVersion;
use launcher_infra::app_paths::AppPaths;
use launcher_infra::download::HttpDownloader;
use launcher_infra::files::LocalFiles;
use launcher_infra::http::client_for;
use launcher_infra::mojang::MojangAssetIndexSource;
use launcher_infra::time::{SystemClock, TokioSleeper};
use launcher_infra::transport::ReqwestTransport;

use crate::args::{InstallAction, InstallCommand};
use crate::progress_printer::{TextProgress, megabytes};

type RealInstall = InstallVersion<
    RetryingDownloader<HttpDownloader<ReqwestTransport>, TokioSleeper>,
    MojangAssetIndexSource<ReqwestTransport>,
    LocalFiles,
>;

/// Runs `install` and turns the outcome into an exit code.
pub async fn run(command: &InstallCommand) -> ExitCode {
    match install(command).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("\nerror: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn install(command: &InstallCommand) -> Result<(), Box<dyn Error>> {
    let options = &command.options;
    let paths = match &options.dir {
        Some(dir) => AppPaths::at(dir),
        None => AppPaths::from_environment()?,
    };
    let allowed = AllowedHosts::official();
    let transport = ReqwestTransport::new(client_for(&allowed)?);
    let version = resolve(&transport, &allowed, &command.id).await?;
    let use_case =
        build(transport, allowed, paths.data_dir()).with_concurrency(options.concurrency);
    let environment = crate::current_environment();
    let target = InstallTarget {
        version: &version,
        environment: &environment,
        verification: options.verification,
    };
    println!("version      {}", version.id);
    println!("data folder  {}", paths.data_dir().display());
    match options.action {
        InstallAction::DryRun => print_plan(&use_case.plan(target).await?),
        InstallAction::Download => {
            let progress = ThrottledProgress::new(TextProgress, SystemClock::new());
            let cancel = CancellationToken::new();
            let work = use_case.install(target, &progress, &cancel);
            tokio::pin!(work);
            // Ctrl+C asks the installation to stop, and it ends at its next check.
            let report = tokio::select! {
                report = &mut work => report?,
                _ = tokio::signal::ctrl_c() => {
                    cancel.cancel();
                    work.await?
                }
            };
            print_report(&report);
        }
    }
    Ok(())
}

async fn resolve(
    transport: &ReqwestTransport,
    allowed: &AllowedHosts,
    id: &VersionId,
) -> Result<ResolvedVersion, Box<dyn Error>> {
    let source = crate::version_sources::version_source(transport.clone(), allowed.clone());
    Ok(ResolveVersion::new(source).execute(id).await?)
}

fn build(transport: ReqwestTransport, allowed: AllowedHosts, root: &Path) -> RealInstall {
    let downloader = RetryingDownloader::new(
        HttpDownloader::new(transport.clone(), allowed.clone(), root),
        TokioSleeper,
        RetryPolicy::default(),
    );
    let asset_indexes = MojangAssetIndexSource::new(transport, allowed, root);
    InstallVersion::new(downloader, asset_indexes, LocalFiles::new(root))
}

fn print_plan(plan: &InstallationPlan) {
    let unknown = match plan.pending_without_size() {
        0 => String::new(),
        count => format!(" (+{count} of unknown size)"),
    };
    println!(
        "to download  {} files, {}{unknown}",
        plan.pending.len(),
        megabytes(plan.pending_bytes())
    );
    println!(
        "to skip      {} files, {}",
        plan.satisfied.len(),
        megabytes(plan.satisfied_bytes())
    );
}

fn print_report(report: &InstallReport) {
    println!(
        "installed    {} files downloaded, {} already valid, {} received",
        report.downloaded_files,
        report.skipped_files,
        megabytes(report.received_bytes)
    );
}
