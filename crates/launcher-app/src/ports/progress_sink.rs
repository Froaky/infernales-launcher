//! Port: telling the user how a long operation is going.

use launcher_domain::relative_path::RelativePath;

/// Receives progress reports. The CLI prints them, the desktop app turns them into events
/// for the window, and tests collect them.
///
/// Reports can be very frequent (one per received chunk); wrap a sink in
/// [`ThrottledProgress`](crate::progress::ThrottledProgress) to forward about ten per second.
pub trait ProgressSink: Sync {
    /// Records the current state of the operation.
    fn report(&self, event: &ProgressEvent<'_>);

    /// The operation moved to `stage`; the next reports count the files of that stage.
    /// Sinks that do not show stages ignore it.
    fn stage(&self, stage: Stage) {
        let _ = stage;
    }
}

/// A step of preparing and starting the game, or of installing mods, in the order they happen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// Downloading the files of the Minecraft version.
    DownloadingVersion,
    /// Downloading the Java runtime the version needs.
    DownloadingJava,
    /// Unpacking the native libraries and placing the legacy assets.
    ExtractingNatives,
    /// Starting the game process.
    Starting,
    /// Asking the mod source for the versions and dependencies of an install.
    ResolvingMods,
    /// Downloading and verifying mods.
    DownloadingMods,
}

/// How far an installation has gone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProgressEvent<'a> {
    /// Files completed.
    pub files_done: usize,
    /// Files to download in total.
    pub files_total: usize,
    /// Bytes received, retried attempts included.
    pub bytes_done: u64,
    /// Bytes to download, counting only files with a published size.
    pub bytes_total: u64,
    /// The file that produced this report, if any.
    pub current: Option<&'a RelativePath>,
}

impl ProgressEvent<'_> {
    /// Whether every file is done: the last report of an operation.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.files_done == self.files_total
    }
}

impl<S: ProgressSink + ?Sized> ProgressSink for &S {
    fn report(&self, event: &ProgressEvent<'_>) {
        (**self).report(event);
    }

    fn stage(&self, stage: Stage) {
        (**self).stage(stage);
    }
}
