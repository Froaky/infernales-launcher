//! Port: waiting without blocking.

use std::future::Future;
use std::time::Duration;

/// Waits for some time. It is a port so retries can be tested without real waits.
pub trait Sleeper: Sync {
    /// Completes after `duration`.
    fn sleep(&self, duration: Duration) -> impl Future<Output = ()> + Send;
}
