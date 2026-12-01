//! Port: how much memory the computer has.

/// Reads the total memory of the computer. It is read when someone asks for it, never in the
/// background.
pub trait SystemMemory: Sync {
    /// The total physical memory in whole megabytes, or `None` when it cannot be read. The
    /// rules fall back to fixed limits then, so a failed reading never blocks the player.
    fn total_mb(&self) -> Option<u32>;
}

impl<M: SystemMemory + ?Sized> SystemMemory for &M {
    fn total_mb(&self) -> Option<u32> {
        (**self).total_mb()
    }
}
