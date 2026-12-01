//! Progress as one line of text that rewrites itself on the terminal.

use launcher_app::ports::{ProgressEvent, ProgressSink, Stage};

const BYTES_PER_MEGABYTE: u64 = 1_000_000;
const BYTES_PER_TENTH: u64 = 100_000;

/// Prints each report on standard error, over the previous one.
#[derive(Debug, Clone, Copy, Default)]
pub struct TextProgress;

impl ProgressSink for TextProgress {
    fn stage(&self, stage: Stage) {
        eprintln!("{}", stage_line(stage));
    }

    fn report(&self, event: &ProgressEvent<'_>) {
        eprint!("\r{}", progress_line(event));
        if event.is_complete() {
            eprintln!();
        }
    }
}

fn progress_line(event: &ProgressEvent<'_>) -> String {
    format!(
        "{}/{} files  {} of {}",
        event.files_done,
        event.files_total,
        megabytes(event.bytes_done),
        megabytes(event.bytes_total)
    )
}

fn stage_line(stage: Stage) -> &'static str {
    match stage {
        Stage::DownloadingVersion => "stage        downloading the version",
        Stage::DownloadingJava => "stage        downloading Java",
        Stage::ExtractingNatives => "stage        extracting natives",
        Stage::Starting => "stage        starting the game",
        Stage::ResolvingMods => "stage        looking up the mods and what they need",
        Stage::DownloadingMods => "stage        downloading and verifying the mods",
    }
}

/// `bytes` in megabytes with one decimal, such as `12.3 MB`.
pub fn megabytes(bytes: u64) -> String {
    format!(
        "{}.{} MB",
        bytes / BYTES_PER_MEGABYTE,
        bytes % BYTES_PER_MEGABYTE / BYTES_PER_TENTH
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_megabytes_with_one_decimal() {
        assert_eq!(megabytes(0), "0.0 MB");
        assert_eq!(megabytes(12_345_678), "12.3 MB");
        assert_eq!(megabytes(999_999), "0.9 MB");
    }

    #[test]
    fn describes_files_and_bytes() {
        let event = ProgressEvent {
            files_done: 3,
            files_total: 10,
            bytes_done: 1_500_000,
            bytes_total: 20_000_000,
            current: None,
        };
        assert_eq!(progress_line(&event), "3/10 files  1.5 MB of 20.0 MB");
    }
}
