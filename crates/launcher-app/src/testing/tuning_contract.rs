//! Contract tests of the tuning ports: [`HardwareProbe`], [`HardwareCorrectionStore`],
//! [`GameOptionsStore`] and [`TuningBackups`]. The adapters of `launcher-infra` and the fakes of
//! this module must pass the same cases.

use std::fmt::Debug;

use launcher_domain::hardware::{DiskKind, HardwareProfile, Screen};
use launcher_domain::instance::{InstanceId, Timestamp};
use launcher_domain::tuning::{OptionChange, OptionKey};

use super::store_contract::{Damage, StoreSubject};
use crate::ports::{
    GameOptionsError, GameOptionsStore, HardwareCorrectionError, HardwareCorrectionStore,
    HardwareProbe, TuningBackupError, TuningBackups,
};

/// What a probe may report, however the computer is made: the same rules a profile typed by the
/// player follows, no memory (it comes from another port), and the same answer twice.
///
/// # Panics
/// Panics, like any failing test, when the implementation breaks the contract.
pub fn check_hardware_probe_contract(probe: &impl HardwareProbe) {
    let profile = probe.probe();

    assert_eq!(
        profile.memory_mb, None,
        "the memory comes from SystemMemory"
    );
    assert_eq!(
        profile.clone().checked(),
        Ok(profile.clone()),
        "names are trimmed and sizes are in range: {profile:?}"
    );
    let mut names = profile.gpu_names.clone();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), profile.gpu_names.len(), "no adapter twice");
    assert_eq!(
        probe.probe(),
        profile,
        "the same computer gives the same profile"
    );
}

fn sample_correction() -> HardwareProfile {
    HardwareProfile {
        cpu_name: Some("Corrected CPU".to_owned()),
        cpu_threads: Some(12),
        memory_mb: Some(16_384),
        gpu_names: vec!["NVIDIA GeForce RTX 3060".to_owned()],
        disk: Some(DiskKind::Ssd),
        screen: Some(Screen {
            width: 2560,
            height: 1440,
        }),
    }
}

/// The corrections store: it keeps what was saved, replaces it, repairs a damaged file and never
/// overwrites one from a newer launcher.
///
/// # Panics
/// Panics, like any failing test, when the implementation breaks the contract.
pub fn check_hardware_correction_store_contract<S, P, G>(make: impl Fn() -> StoreSubject<S, P, G>)
where
    S: HardwareCorrectionStore,
    P: Fn(Damage),
{
    let memory_only = HardwareProfile {
        memory_mb: Some(8192),
        ..HardwareProfile::default()
    };

    let subject = make();
    assert_eq!(subject.store.load(), Ok(None));
    assert_eq!(subject.store.save(&sample_correction()), Ok(()));
    assert_eq!(subject.store.load(), Ok(Some(sample_correction())));
    assert_eq!(subject.store.save(&memory_only), Ok(()));
    assert_eq!(
        subject.store.load(),
        Ok(Some(memory_only.clone())),
        "saving replaces the previous correction"
    );
    assert_eq!(subject.store.save(&HardwareProfile::default()), Ok(()));
    assert_eq!(subject.store.load(), Ok(Some(HardwareProfile::default())));

    let corrupt = make();
    (corrupt.plant)(Damage::Corrupt);
    assert_eq!(corrupt.store.load(), Err(HardwareCorrectionError::Corrupt));
    assert_eq!(
        corrupt.store.save(&memory_only),
        Ok(()),
        "saving repairs it"
    );
    assert_eq!(corrupt.store.load(), Ok(Some(memory_only.clone())));

    let newer = make();
    (newer.plant)(Damage::NewerSchema);
    let refusal = HardwareCorrectionError::UnsupportedSchema {
        version: super::NEWER_SCHEMA,
    };
    assert_eq!(newer.store.load(), Err(refusal));
    assert_eq!(newer.store.save(&memory_only), Err(refusal));
    assert_eq!(newer.store.load(), Err(refusal), "still untouched");
}

/// A [`GameOptionsStore`] under test, with an instance and a way to make its file unreadable.
pub struct OptionsSubject<S, P, G> {
    /// The implementation under test.
    pub store: S,
    /// An instance whose game folder exists and has no `options.txt` yet.
    pub instance: InstanceId,
    /// Makes the file of `instance` something that is not text.
    pub plant_unreadable: P,
    /// Kept alive until the case ends.
    pub keep_alive: G,
}

fn change(key: OptionKey, value: &str) -> OptionChange {
    OptionChange {
        key,
        value: value.to_owned(),
    }
}

/// `options.txt`: nothing before the game writes it, updates create and merge, and a file that
/// is not text is refused and left alone.
///
/// # Panics
/// Panics, like any failing test, when the implementation breaks the contract.
pub fn check_game_options_store_contract<S, P, G>(make: impl Fn() -> OptionsSubject<S, P, G>)
where
    S: GameOptionsStore,
    P: Fn(),
{
    let subject = make();
    let (store, id) = (&subject.store, &subject.instance);
    assert_eq!(
        store.read(id),
        Ok(None),
        "no file before the game writes it"
    );
    assert_eq!(
        store.update(id, &[change(OptionKey::RenderDistance, "8")]),
        Ok(())
    );
    let options = store.read(id).unwrap_or_else(|_| unreachable!());
    let options = options.unwrap_or_else(|| unreachable!("the update creates the file"));
    assert_eq!(options.get(OptionKey::RenderDistance), Some("8"));
    assert_eq!(options.get(OptionKey::MaxFps), None);

    let merged = [
        change(OptionKey::MaxFps, "60"),
        change(OptionKey::RenderDistance, "12"),
    ];
    assert_eq!(store.update(id, &merged), Ok(()));
    let options = store.read(id).ok().flatten().unwrap_or_default();
    assert_eq!(options.get(OptionKey::RenderDistance), Some("12"));
    assert_eq!(options.get(OptionKey::MaxFps), Some("60"));
    assert_eq!(options.get(OptionKey::Particles), None);

    let broken = make();
    (broken.plant_unreadable)();
    assert_eq!(
        broken.store.read(&broken.instance),
        Err(GameOptionsError::Unreadable)
    );
    assert_eq!(
        broken
            .store
            .update(&broken.instance, &[change(OptionKey::MaxFps, "60")]),
        Err(GameOptionsError::Unreadable)
    );
}

/// A [`TuningBackups`] under test, with the files it copies.
pub struct BackupSubject<B, Prepare, Mutate, Observe, G> {
    /// The implementation under test.
    pub backups: B,
    /// An instance with an `instance.json`.
    pub instance: InstanceId,
    /// Sets the files up: `true` gives the instance an `options.txt`, `false` leaves it without.
    pub prepare: Prepare,
    /// Changes `instance.json` and writes `options.txt`, as applying a configuration does.
    pub mutate: Mutate,
    /// The files as they are, in a form that compares equal when they are byte for byte equal.
    pub observe: Observe,
    /// Kept alive until the case ends.
    pub keep_alive: G,
}

/// Backups: a restored copy gives back the files exactly (also the absence of `options.txt`),
/// copies are kept until discarded, the latest wins, and nothing invents a copy.
///
/// # Panics
/// Panics, like any failing test, when the implementation breaks the contract.
pub fn check_tuning_backups_contract<B, Prepare, Mutate, Observe, Seen, G>(
    make: impl Fn() -> BackupSubject<B, Prepare, Mutate, Observe, G>,
) where
    B: TuningBackups,
    Prepare: Fn(bool),
    Mutate: Fn(),
    Observe: Fn() -> Seen,
    Seen: PartialEq + Debug,
{
    check_restore_gives_back_the_files(&make);
    check_copies_are_ordered_and_discarded(&make);
}

fn check_restore_gives_back_the_files<B, Prepare, Mutate, Observe, Seen, G>(
    make: &impl Fn() -> BackupSubject<B, Prepare, Mutate, Observe, G>,
) where
    B: TuningBackups,
    Prepare: Fn(bool),
    Mutate: Fn(),
    Observe: Fn() -> Seen,
    Seen: PartialEq + Debug,
{
    for has_options in [true, false] {
        let subject = make();
        let (backups, id) = (&subject.backups, &subject.instance);
        (subject.prepare)(has_options);
        let before = (subject.observe)();
        assert_eq!(backups.latest(id), Ok(None));

        let backup = backups
            .create(id, Timestamp::from_unix_seconds(1_000))
            .unwrap_or_else(|_| unreachable!());
        assert_eq!(backup.taken_at, Timestamp::from_unix_seconds(1_000));
        (subject.mutate)();
        assert_ne!((subject.observe)(), before, "the change reached the files");

        assert_eq!(backups.restore(id, &backup), Ok(()));
        assert_eq!(
            (subject.observe)(),
            before,
            "options present: {has_options}"
        );
        (subject.mutate)();
        assert_eq!(
            backups.restore(id, &backup),
            Ok(()),
            "a copy outlives a restore"
        );
        assert_eq!((subject.observe)(), before);
    }
}

fn check_copies_are_ordered_and_discarded<B, Prepare, Mutate, Observe, Seen, G>(
    make: &impl Fn() -> BackupSubject<B, Prepare, Mutate, Observe, G>,
) where
    B: TuningBackups,
    Prepare: Fn(bool),
    Mutate: Fn(),
    Observe: Fn() -> Seen,
    Seen: PartialEq + Debug,
{
    let subject = make();
    let (backups, id) = (&subject.backups, &subject.instance);
    (subject.prepare)(true);
    let first = backups
        .create(id, Timestamp::from_unix_seconds(2_000))
        .unwrap_or_else(|_| unreachable!());
    let second = backups
        .create(id, Timestamp::from_unix_seconds(2_000))
        .unwrap_or_else(|_| unreachable!());
    assert!(
        second.taken_at > first.taken_at,
        "copies never share a moment"
    );
    assert_eq!(backups.latest(id), Ok(Some(second)));
    assert_eq!(backups.discard(id, &second), Ok(()));
    assert_eq!(backups.latest(id), Ok(Some(first)));
    assert_eq!(
        backups.discard(id, &second),
        Ok(()),
        "discarding twice is fine"
    );
    assert_eq!(
        backups.restore(id, &second),
        Err(TuningBackupError::NotFound)
    );
    assert_eq!(backups.discard(id, &first), Ok(()));
    assert_eq!(backups.latest(id), Ok(None));
}
