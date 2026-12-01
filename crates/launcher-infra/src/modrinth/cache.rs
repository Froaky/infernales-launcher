//! A small in-memory cache of Modrinth answers, so the same page of results or the same
//! project is not requested again within a minute.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

/// How long an answer is reused.
pub(super) const TTL: Duration = Duration::from_secs(60);
/// The most answers kept. Oldest ones go first.
const CAPACITY: usize = 48;
/// Larger answers are not kept: they are the rare big list, not the repeated one.
const MAX_KEPT_BYTES: usize = 512 * 1024;

#[derive(Debug)]
struct Entry {
    key: String,
    stored_at: Duration,
    body: Arc<[u8]>,
}

/// Answers by address. `now` is a monotonic time (a [`Clock`](launcher_app::ports::Clock)), so
/// tests decide what time it is.
#[derive(Debug, Default)]
pub(super) struct ResponseCache {
    entries: Mutex<Vec<Entry>>,
}

impl ResponseCache {
    /// The answer kept for `key`, if it is still fresh at `now`.
    pub fn get(&self, key: &str, now: Duration) -> Option<Arc<[u8]>> {
        let entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        entries
            .iter()
            .find(|entry| entry.key == key && now.saturating_sub(entry.stored_at) < TTL)
            .map(|entry| Arc::clone(&entry.body))
    }

    /// Keeps `body` as the answer for `key` from `now` on.
    pub fn insert(&self, key: &str, now: Duration, body: &Arc<[u8]>) {
        if body.len() > MAX_KEPT_BYTES {
            return;
        }
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        entries.retain(|entry| entry.key != key && now.saturating_sub(entry.stored_at) < TTL);
        if entries.len() >= CAPACITY {
            entries.remove(0);
        }
        entries.push(Entry {
            key: key.to_owned(),
            stored_at: now,
            body: Arc::clone(body),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(text: &str) -> Arc<[u8]> {
        Arc::from(text.as_bytes())
    }

    #[test]
    fn serves_an_answer_until_it_goes_stale() {
        let cache = ResponseCache::default();
        cache.insert("a", Duration::from_secs(10), &body("one"));

        assert_eq!(
            cache.get("a", Duration::from_secs(69)).as_deref(),
            Some(&b"one"[..])
        );
        assert!(cache.get("a", Duration::from_secs(70)).is_none());
        assert!(cache.get("b", Duration::from_secs(11)).is_none());
    }

    #[test]
    fn a_newer_answer_replaces_the_old_one() {
        let cache = ResponseCache::default();
        cache.insert("a", Duration::from_secs(0), &body("one"));
        cache.insert("a", Duration::from_secs(5), &body("two"));

        assert_eq!(
            cache.get("a", Duration::from_secs(6)).as_deref(),
            Some(&b"two"[..])
        );
    }

    #[test]
    fn keeps_a_bounded_number_of_answers_and_drops_the_oldest() {
        let cache = ResponseCache::default();
        for number in 0..=CAPACITY {
            cache.insert(&number.to_string(), Duration::from_secs(1), &body("x"));
        }

        assert!(cache.get("0", Duration::from_secs(2)).is_none());
        assert!(cache.get("1", Duration::from_secs(2)).is_some());
        assert!(
            cache
                .get(&CAPACITY.to_string(), Duration::from_secs(2))
                .is_some()
        );
    }

    #[test]
    fn does_not_keep_very_large_answers() {
        let cache = ResponseCache::default();
        let large: Arc<[u8]> = Arc::from(vec![0_u8; MAX_KEPT_BYTES + 1]);

        cache.insert("big", Duration::from_secs(0), &large);

        assert!(cache.get("big", Duration::from_secs(1)).is_none());
    }
}
