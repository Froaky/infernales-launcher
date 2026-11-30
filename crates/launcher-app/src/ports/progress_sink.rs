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
}
