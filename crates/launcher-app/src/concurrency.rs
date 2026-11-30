//! Runs several futures at once, with a limit, without depending on a runtime.
//!
//! The use cases cannot use `tokio` (`AGENTS.md`, section 2), so this is a small, portable
//! version of "for each, at most N at a time". It polls the running futures from the task
//! that awaits it; with a limit of a few futures, polling all of them on each wake-up costs
//! nothing noticeable.

use std::future::{Future, poll_fn};
use std::num::NonZeroUsize;
use std::pin::Pin;
use std::task::{Context, Poll};

/// Calls `start` for every item and awaits the futures, at most `limit` at a time.
///
/// Stops at the first error and drops the futures still running, which cancels them.
pub(crate) async fn try_for_each_concurrent<I, F, Fut, E>(
    items: I,
    limit: NonZeroUsize,
    start: F,
) -> Result<(), E>
where
    I: IntoIterator,
    F: FnMut(I::Item) -> Fut,
    Fut: Future<Output = Result<(), E>>,
{
    let mut queue = Queue {
        pending: items.into_iter(),
        start,
        running: Vec::with_capacity(limit.get()),
        limit: limit.get(),
    };
    poll_fn(|context| queue.poll(context)).await
}

struct Queue<P, F, Fut> {
    pending: P,
    start: F,
    running: Vec<Pin<Box<Fut>>>,
    limit: usize,
}

impl<P, F, Fut, E> Queue<P, F, Fut>
where
    P: Iterator,
    F: FnMut(P::Item) -> Fut,
    Fut: Future<Output = Result<(), E>>,
{
    fn poll(&mut self, context: &mut Context<'_>) -> Poll<Result<(), E>> {
        loop {
            self.fill();
            if self.running.is_empty() {
                return Poll::Ready(Ok(()));
            }
            match self.poll_running(context) {
                Poll::Ready(Ok(())) => {}
                other => return other,
            }
        }
    }

    /// Starts items until `limit` futures are running or none are left.
    fn fill(&mut self) {
        while self.running.len() < self.limit {
            let Some(item) = self.pending.next() else {
                return;
            };
            self.running.push(Box::pin((self.start)(item)));
        }
    }

    /// Polls every running future once. Ready when at least one finished (so more can start),
    /// pending when none did.
    fn poll_running(&mut self, context: &mut Context<'_>) -> Poll<Result<(), E>> {
        let before = self.running.len();
        let mut index = 0;
        while index < self.running.len() {
            match self.running[index].as_mut().poll(context) {
                Poll::Ready(Ok(())) => {
                    drop(self.running.swap_remove(index));
                }
                Poll::Ready(Err(error)) => return Poll::Ready(Err(error)),
                Poll::Pending => index += 1,
            }
        }
        if self.running.len() < before {
            Poll::Ready(Ok(()))
        } else {
            Poll::Pending
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    fn limit(value: usize) -> NonZeroUsize {
        NonZeroUsize::new(value).unwrap()
    }

    /// Pending once, then ready: forces the queue to interleave futures.
    async fn yield_once() {
        let mut yielded = false;
        poll_fn(|context| {
            if yielded {
                Poll::Ready(())
            } else {
                yielded = true;
                context.waker().wake_by_ref();
                Poll::Pending
            }
        })
        .await;
    }

    #[tokio::test]
    async fn never_runs_more_than_the_limit_at_once() {
        let running = Cell::new(0);
        let most = Cell::new(0);

        let result: Result<(), ()> = try_for_each_concurrent(0..20, limit(3), |_| async {
            running.set(running.get() + 1);
            most.set(most.get().max(running.get()));
            yield_once().await;
            running.set(running.get() - 1);
            Ok(())
        })
        .await;

        assert_eq!(result, Ok(()));
        assert_eq!(most.get(), 3);
        assert_eq!(running.get(), 0);
    }

    #[tokio::test]
    async fn runs_every_item() {
        let done = Cell::new(0);

        let result: Result<(), ()> = try_for_each_concurrent(0..50, limit(8), |_| async {
            yield_once().await;
            done.set(done.get() + 1);
            Ok(())
        })
        .await;

        assert_eq!(result, Ok(()));
        assert_eq!(done.get(), 50);
    }

    #[tokio::test]
    async fn stops_at_the_first_error_without_starting_more() {
        let started = Cell::new(0);

        let result = try_for_each_concurrent(0..100, limit(2), |item| {
            started.set(started.get() + 1);
            async move {
                yield_once().await;
                if item == 3 { Err(item) } else { Ok(()) }
            }
        })
        .await;

        assert_eq!(result, Err(3));
        assert!(started.get() < 10, "started {}", started.get());
    }

    #[tokio::test]
    async fn completes_at_once_without_items() {
        let result: Result<(), ()> =
            try_for_each_concurrent(std::iter::empty::<u8>(), limit(8), |_| async { Ok(()) }).await;

        assert_eq!(result, Ok(()));
    }
}
