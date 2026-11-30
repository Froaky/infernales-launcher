//! Port: the passing of time.

use std::time::Duration;

/// A monotonic clock, so that time enters the use cases through a port and tests stay
/// deterministic.
pub trait Clock: Sync {
    /// Time elapsed since an arbitrary, fixed starting point. Never goes backwards.
    fn elapsed(&self) -> Duration;
}

impl<C: Clock + ?Sized> Clock for &C {
    fn elapsed(&self) -> Duration {
        (**self).elapsed()
    }
}
