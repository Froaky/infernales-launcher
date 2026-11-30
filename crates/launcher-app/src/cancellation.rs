//! Cooperative cancellation of long operations.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// A flag shared between whoever starts a long operation and the operation itself.
///
/// Long operations check it at every step (each file, each chunk, each wait) and stop with a
/// "cancelled" error, cleaning up what they left half done. Clones share the same flag.
///
/// # Examples
///
/// ```
/// use launcher_app::cancellation::CancellationToken;
///
/// let token = CancellationToken::new();
/// let seen_by_the_operation = token.clone();
/// token.cancel();
/// assert!(seen_by_the_operation.is_cancelled());
/// ```
#[derive(Debug, Clone, Default)]
pub struct CancellationToken(Arc<AtomicBool>);

impl CancellationToken {
    /// A token that has not been cancelled.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Asks every holder of the token to stop.
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    /// Whether [`CancellationToken::cancel`] was called on any clone.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_not_cancelled() {
        assert!(!CancellationToken::new().is_cancelled());
    }

    #[test]
    fn cancelling_a_clone_cancels_every_holder() {
        let token = CancellationToken::new();
        token.clone().cancel();
        assert!(token.is_cancelled());
    }
}
