//! A [`Sleeper`] that does not wait.

use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use crate::cancellation::CancellationToken;
use crate::ports::Sleeper;

/// Records every requested wait and returns at once. It can also cancel a token while
/// "sleeping", to test cancellation in the middle of a wait.
#[derive(Debug, Default)]
pub struct FakeSleeper {
    waits: Mutex<Vec<Duration>>,
    cancels: Option<CancellationToken>,
}

impl FakeSleeper {
    /// A sleeper that only records.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A sleeper that cancels `token` on its first wait.
    #[must_use]
    pub fn cancelling(token: CancellationToken) -> Self {
        Self {
            waits: Mutex::default(),
            cancels: Some(token),
        }
    }

    /// The waits requested so far, in order.
    #[must_use]
    pub fn waits(&self) -> Vec<Duration> {
        self.waits
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Sleeper for FakeSleeper {
    fn sleep(&self, duration: Duration) -> impl Future<Output = ()> + Send {
        self.waits
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(duration);
        if let Some(token) = &self.cancels {
            token.cancel();
        }
        std::future::ready(())
    }
}
