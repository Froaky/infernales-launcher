//! In-memory fakes of the ports, and the contract tests every implementation must pass.
//!
//! Only compiled for this crate's own tests or when the `testing` feature is enabled, so they
//! never reach a release build.

mod asset_index_source;
pub mod contract;
mod downloads;
mod game_process;
mod java_runtime_source;
mod natives;
pub mod process_contract;
mod progress;
mod runtime_files;
mod sleeper;
mod version_catalog;
mod version_source;

pub use asset_index_source::InMemoryAssetIndexSource;
pub use downloads::{FakeDownloader, FakeSha1, InMemoryDisk};
pub use game_process::{Script, ScriptedGameLauncher, ScriptedProcess};
pub use java_runtime_source::InMemoryJavaRuntimeSource;
pub use natives::RecordingNativesExtractor;
pub use progress::{ManualClock, RecordedEvent, RecordingProgress};
pub use runtime_files::RecordingRuntimeFiles;
pub use sleeper::FakeSleeper;
pub use version_catalog::InMemoryVersionCatalog;
pub use version_source::InMemoryVersionSource;

#[cfg(test)]
mod tests {
    use launcher_domain::launch::LaunchCommand;

    use super::*;

    #[tokio::test]
    async fn the_scripted_launcher_honours_the_game_launcher_contract() {
        let command =
            |program: &str| LaunchCommand::new(program.to_owned(), Vec::new(), "game".to_owned());
        let launcher = ScriptedGameLauncher::new()
            .program("talking", Script::exiting(&["out"], &["err"], 3))
            .program("waiting", Script::waiting());
        process_contract::check_game_launcher_contract(process_contract::ProcessSubject {
            launcher,
            talking: command("talking"),
            waiting: command("waiting"),
            missing: command("missing"),
        })
        .await;
    }

    #[tokio::test]
    async fn the_fake_downloader_honours_the_downloader_contract() {
        contract::check_downloader_contract(&FakeSha1, |served| {
            let disk = InMemoryDisk::new(FakeSha1);
            let downloader = served.iter().fold(
                FakeDownloader::new(disk.clone()),
                |downloader, (url, content)| downloader.serve(url, content),
            );
            contract::Subject {
                downloader,
                files: disk,
                keep_alive: (),
            }
        })
        .await;
    }
}
