//! A [`GameLogStore`] in memory, and the contract its adapters must pass.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use launcher_domain::game_log_file::{KEPT_LOG_FILES, files_to_delete, log_file_name};
use launcher_domain::instance::{InstanceId, Timestamp};

use crate::ports::{GameLogStore, LogStoreError, LogWriter};

/// How many files of the same second a store tries to name before giving up.
const MAX_REPEATS: u32 = 1000;

type Files = BTreeMap<InstanceId, BTreeMap<String, Vec<String>>>;

#[derive(Debug, Default)]
struct Shared {
    files: Mutex<Files>,
    is_failing: AtomicBool,
}

/// A [`GameLogStore`] in memory. It rotates like the real one.
#[derive(Debug, Default, Clone)]
pub struct InMemoryGameLogs(Arc<Shared>);

impl InMemoryGameLogs {
    /// A store with no files.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The files of `instance` as (name, lines), oldest name first.
    #[must_use]
    pub fn files(&self, instance: &InstanceId) -> Vec<(String, Vec<String>)> {
        self.lock()
            .get(instance)
            .map(|files| {
                files
                    .iter()
                    .map(|(name, lines)| (name.clone(), lines.clone()))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Makes creating files and writing to them fail from now on.
    pub fn fail_writes_from_now_on(&self) {
        self.0.is_failing.store(true, Ordering::Relaxed);
    }

    /// Lets writes succeed again.
    pub fn stop_failing(&self) {
        self.0.is_failing.store(false, Ordering::Relaxed);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Files> {
        self.0.files.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl GameLogStore for InMemoryGameLogs {
    fn create(
        &self,
        instance: &InstanceId,
        started: Timestamp,
    ) -> Result<Box<dyn LogWriter>, LogStoreError> {
        if self.0.is_failing.load(Ordering::Relaxed) {
            return Err(LogStoreError);
        }
        let name = {
            let mut all = self.lock();
            let files = all.entry(instance.clone()).or_default();
            let name = (0..MAX_REPEATS)
                .map(|repeat| log_file_name(started, repeat))
                .find(|name| !files.contains_key(name))
                .ok_or(LogStoreError)?;
            files.insert(name.clone(), Vec::new());
            let names: Vec<String> = files.keys().cloned().collect();
            for doomed in files_to_delete(&names, KEPT_LOG_FILES) {
                files.remove(&doomed);
            }
            name
        };
        Ok(Box::new(MemoryWriter {
            store: self.clone(),
            instance: instance.clone(),
            name,
        }))
    }
}

struct MemoryWriter {
    store: InMemoryGameLogs,
    instance: InstanceId,
    name: String,
}

impl LogWriter for MemoryWriter {
    fn write_line(&mut self, line: &str) -> Result<(), LogStoreError> {
        if self.store.0.is_failing.load(Ordering::Relaxed) {
            return Err(LogStoreError);
        }
        let mut all = self.store.lock();
        // The file may have been rotated away by newer plays: then there is nothing to write.
        if let Some(lines) = all
            .get_mut(&self.instance)
            .and_then(|files| files.get_mut(&self.name))
        {
            lines.push(line.to_owned());
        }
        Ok(())
    }
}

/// What the contract needs to look at the files a store wrote.
pub struct LogSubject<S, R, G> {
    /// The store under test.
    pub store: S,
    /// The files of an instance as (name, lines), in any order.
    pub read: R,
    /// Kept alive until the case ends (a temporary folder, for example).
    pub keep_alive: G,
}

/// Runs every case of the [`GameLogStore`] contract, each on a fresh subject.
///
/// # Panics
/// When the implementation breaks the contract.
pub fn check_game_log_store_contract<S, R, G>(make: impl Fn() -> LogSubject<S, R, G>)
where
    S: GameLogStore,
    R: Fn(&InstanceId) -> Vec<(String, Vec<String>)>,
{
    writes_the_lines_of_a_play_in_order(&make());
    separates_plays_of_the_same_second(&make());
    keeps_only_the_newest_files(&make());
}

const START: u64 = 1_764_600_000;

fn names_of<S, R, G>(subject: &LogSubject<S, R, G>, instance: &InstanceId) -> Vec<String>
where
    R: Fn(&InstanceId) -> Vec<(String, Vec<String>)>,
{
    let mut names: Vec<String> = (subject.read)(instance)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    names.sort();
    names
}

fn writes_the_lines_of_a_play_in_order<S, R, G>(subject: &LogSubject<S, R, G>)
where
    S: GameLogStore,
    R: Fn(&InstanceId) -> Vec<(String, Vec<String>)>,
{
    let instance = InstanceId::from_bits(1);
    let started = Timestamp::from_unix_seconds(START);
    let mut writer = subject
        .store
        .create(&instance, started)
        .unwrap_or_else(|_| unreachable!());
    for line in ["first", "second with ñ", ""] {
        assert_eq!(writer.write_line(line), Ok(()));
    }

    let expected = vec![
        "first".to_owned(),
        "second with ñ".to_owned(),
        String::new(),
    ];
    assert_eq!(
        (subject.read)(&instance),
        [(log_file_name(started, 0), expected)]
    );
    assert!(
        (subject.read)(&InstanceId::from_bits(2)).is_empty(),
        "instances do not mix"
    );
}

fn separates_plays_of_the_same_second<S, R, G>(subject: &LogSubject<S, R, G>)
where
    S: GameLogStore,
    R: Fn(&InstanceId) -> Vec<(String, Vec<String>)>,
{
    let instance = InstanceId::from_bits(1);
    for _ in 0..2 {
        let _ = subject
            .store
            .create(&instance, Timestamp::from_unix_seconds(START));
    }

    let names = names_of(subject, &instance);
    assert_eq!(names.len(), 2);
    assert_ne!(names[0], names[1]);
}

fn keeps_only_the_newest_files<S, R, G>(subject: &LogSubject<S, R, G>)
where
    S: GameLogStore,
    R: Fn(&InstanceId) -> Vec<(String, Vec<String>)>,
{
    let instance = InstanceId::from_bits(1);
    let other = InstanceId::from_bits(2);
    let _ = subject
        .store
        .create(&other, Timestamp::from_unix_seconds(START));
    let plays = KEPT_LOG_FILES as u64 + 2;
    for second in 0..plays {
        let started = Timestamp::from_unix_seconds(START + second);
        let mut writer = subject
            .store
            .create(&instance, started)
            .unwrap_or_else(|_| unreachable!());
        let _ = writer.write_line("x");
    }

    let names = names_of(subject, &instance);
    let name_at = |second: u64| log_file_name(Timestamp::from_unix_seconds(START + second), 0);
    assert_eq!(names.len(), KEPT_LOG_FILES);
    assert_eq!(names.first(), Some(&name_at(2)));
    assert_eq!(names.last(), Some(&name_at(plays - 1)));
    assert_eq!(
        (subject.read)(&other).len(),
        1,
        "other instances are untouched"
    );
}
