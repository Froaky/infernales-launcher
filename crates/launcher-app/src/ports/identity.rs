//! Ports: the current date and new identifiers, so use cases stay deterministic in tests.

use launcher_domain::instance::{InstanceId, Timestamp};

/// The date and time of the calendar, as opposed to the monotonic [`Clock`](super::Clock).
pub trait WallClock: Sync {
    /// Now, in whole seconds since the Unix epoch.
    fn now(&self) -> Timestamp;
}

impl<W: WallClock + ?Sized> WallClock for &W {
    fn now(&self) -> Timestamp {
        (**self).now()
    }
}

/// Creates identifiers for new instances.
pub trait InstanceIds: Sync {
    /// An identifier no other instance is likely to have.
    fn new_id(&self) -> InstanceId;
}

impl<I: InstanceIds + ?Sized> InstanceIds for &I {
    fn new_id(&self) -> InstanceId {
        (**self).new_id()
    }
}
