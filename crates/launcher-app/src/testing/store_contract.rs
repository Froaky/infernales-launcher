//! Contract tests of [`InstanceRepository`], [`AccountStore`] and [`SettingsStore`]. The JSON adapters of
//! `launcher-infra` and the fakes of this module must pass the same cases.

use launcher_domain::account::PlayerName;
use launcher_domain::instance::{Instance, InstanceId, InstanceName, Loader, Timestamp};
use launcher_domain::launch::{DisplayMode, JvmArguments, Memory, Resolution};
use launcher_domain::loader::LoaderVersion;
use launcher_domain::settings::{Language, LauncherSettings, OnGameStart};
use launcher_domain::version::VersionId;

use crate::ports::{
    AccountStore, AccountStoreError, InstanceEntry, InstanceRepository, InstanceStoreError,
    SettingsStore, SettingsStoreError,
};

/// How a planted file is damaged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Damage {
    /// Unreadable content.
    Corrupt,
    /// A format version newer than this launcher knows ([`NEWER_SCHEMA`](super::NEWER_SCHEMA)).
    NewerSchema,
}

/// What a contract case needs: the store under test, a way to plant damaged files in it, and
/// anything that must live as long as them (a temporary folder, for example).
pub struct StoreSubject<S, P, G> {
    /// The implementation under test.
    pub store: S,
    /// Plants a damaged file; for instances, the identifier says which one.
    pub plant: P,
    /// Kept alive until the case ends.
    pub keep_alive: G,
}

/// An instance for the contract.
#[must_use]
pub fn sample_instance(bits: u64) -> Instance {
    Instance {
        id: InstanceId::from_bits(bits),
        name: InstanceName::parse("Año nuevo (1.7)").unwrap_or_else(|_| unreachable!()),
        version: VersionId::parse("1.7.10").unwrap_or_else(|_| unreachable!()),
        loader: Loader::Vanilla,
        memory: Memory::with_maximum(3072).unwrap_or_else(|_| unreachable!()),
        jvm_arguments: JvmArguments::parse(["-XX:+UseG1GC", "-Dname=a b"])
            .unwrap_or_else(|_| unreachable!()),
        display: Resolution::new(1280, 720).map_or(DisplayMode::Fullscreen, DisplayMode::Window),
        created_at: Timestamp::from_unix_seconds(1_764_000_000),
        last_played: None,
    }
}

/// Runs every case of the [`InstanceRepository`] contract, each on a fresh subject.
///
/// # Panics
/// When the implementation breaks the contract.
pub fn check_instance_repository_contract<R, P, G>(make: impl Fn() -> StoreSubject<R, P, G>)
where
    R: InstanceRepository,
    P: Fn(&InstanceId, Damage),
{
    starts_empty(&make());
    keeps_what_is_saved(&make());
    keeps_the_loader_of_what_is_saved(&make());
    replaces_on_save(&make());
    reports_unknown_instances(&make());
    deletes_instances(&make());
    lists_damaged_instances_without_touching_them(&make(), Damage::Corrupt);
    lists_damaged_instances_without_touching_them(&make(), Damage::NewerSchema);
}

fn starts_empty<R: InstanceRepository, P, G>(subject: &StoreSubject<R, P, G>) {
    assert_eq!(subject.store.list(), Ok(Vec::new()));
}

fn keeps_what_is_saved<R: InstanceRepository, P, G>(subject: &StoreSubject<R, P, G>) {
    let instance = sample_instance(1);
    subject
        .store
        .save(&instance)
        .unwrap_or_else(|_| unreachable!());

    assert_eq!(subject.store.get(&instance.id), Ok(instance.clone()));
    assert_eq!(
        subject.store.list(),
        Ok(vec![InstanceEntry::Readable(instance)])
    );
}

fn keeps_the_loader_of_what_is_saved<R: InstanceRepository, P, G>(subject: &StoreSubject<R, P, G>) {
    let loader_version = LoaderVersion::parse("0.20.1").unwrap_or_else(|_| unreachable!());
    let instance = Instance {
        loader: Loader::Fabric { loader_version },
        ..sample_instance(5)
    };
    subject
        .store
        .save(&instance)
        .unwrap_or_else(|_| unreachable!());

    assert_eq!(subject.store.get(&instance.id), Ok(instance));
}

fn replaces_on_save<R: InstanceRepository, P, G>(subject: &StoreSubject<R, P, G>) {
    let mut instance = sample_instance(2);
    subject
        .store
        .save(&instance)
        .unwrap_or_else(|_| unreachable!());
    instance.last_played = Some(Timestamp::from_unix_seconds(1_764_100_000));
    subject
        .store
        .save(&instance)
        .unwrap_or_else(|_| unreachable!());

    assert_eq!(subject.store.get(&instance.id), Ok(instance));
    assert_eq!(subject.store.list().map(|list| list.len()), Ok(1));
}

fn reports_unknown_instances<R: InstanceRepository, P, G>(subject: &StoreSubject<R, P, G>) {
    let id = InstanceId::from_bits(404);
    assert_eq!(subject.store.get(&id), Err(InstanceStoreError::NotFound));
    assert_eq!(subject.store.delete(&id), Err(InstanceStoreError::NotFound));
}

fn deletes_instances<R: InstanceRepository, P, G>(subject: &StoreSubject<R, P, G>) {
    let kept = sample_instance(3);
    let deleted = sample_instance(4);
    subject.store.save(&kept).unwrap_or_else(|_| unreachable!());
    subject
        .store
        .save(&deleted)
        .unwrap_or_else(|_| unreachable!());

    assert_eq!(subject.store.delete(&deleted.id), Ok(()));

    assert_eq!(
        subject.store.get(&deleted.id),
        Err(InstanceStoreError::NotFound)
    );
    assert_eq!(
        subject.store.list(),
        Ok(vec![InstanceEntry::Readable(kept)])
    );
}

fn lists_damaged_instances_without_touching_them<R, P, G>(
    subject: &StoreSubject<R, P, G>,
    damage: Damage,
) where
    R: InstanceRepository,
    P: Fn(&InstanceId, Damage),
{
    let id = InstanceId::from_bits(5);
    (subject.plant)(&id, damage);
    let problem = match damage {
        Damage::Corrupt => InstanceStoreError::Corrupt,
        Damage::NewerSchema => InstanceStoreError::UnsupportedSchema {
            version: super::NEWER_SCHEMA,
        },
    };
    subject
        .store
        .save(&sample_instance(6))
        .unwrap_or_else(|_| unreachable!());

    assert_eq!(subject.store.get(&id), Err(problem));
    let list = subject.store.list().unwrap_or_default();
    assert!(list.contains(&InstanceEntry::Broken {
        id: id.clone(),
        problem
    }));
    assert_eq!(subject.store.get(&id), Err(problem), "still untouched");
    assert_eq!(subject.store.delete(&id), Ok(()));
    assert_eq!(subject.store.get(&id), Err(InstanceStoreError::NotFound));
}

/// Runs every case of the [`AccountStore`] contract, each on a fresh subject.
///
/// # Panics
/// When the implementation breaks the contract.
pub fn check_account_store_contract<S, P, G>(make: impl Fn() -> StoreSubject<S, P, G>)
where
    S: AccountStore,
    P: Fn(Damage),
{
    let subject = make();
    assert_eq!(subject.store.load(), Ok(None));
    let steve = PlayerName::parse("Steve").unwrap_or_else(|_| unreachable!());
    let alex = PlayerName::parse("Alex_2").unwrap_or_else(|_| unreachable!());
    assert_eq!(subject.store.save(&steve), Ok(()));
    assert_eq!(subject.store.load(), Ok(Some(steve)));
    assert_eq!(subject.store.save(&alex), Ok(()));
    assert_eq!(subject.store.load(), Ok(Some(alex.clone())));

    let corrupt = make();
    (corrupt.plant)(Damage::Corrupt);
    assert_eq!(corrupt.store.load(), Err(AccountStoreError::Corrupt));
    assert_eq!(corrupt.store.save(&alex), Ok(()), "a new choice repairs it");
    assert_eq!(corrupt.store.load(), Ok(Some(alex)));

    // A newer launcher may keep more than one account there: never overwrite it.
    let newer = make();
    (newer.plant)(Damage::NewerSchema);
    let refusal = AccountStoreError::UnsupportedSchema {
        version: super::NEWER_SCHEMA,
    };
    assert_eq!(newer.store.load(), Err(refusal));
    assert_eq!(newer.store.save(&steve_again()), Err(refusal));
    assert_eq!(newer.store.load(), Err(refusal), "still untouched");
}

fn steve_again() -> PlayerName {
    PlayerName::parse("Steve").unwrap_or_else(|_| unreachable!())
}

/// Runs every case of the [`SettingsStore`] contract, each on a fresh subject.
///
/// # Panics
/// When the implementation breaks the contract.
pub fn check_settings_store_contract<S, P, G>(make: impl Fn() -> StoreSubject<S, P, G>)
where
    S: SettingsStore,
    P: Fn(Damage),
{
    let english_and_minimized = LauncherSettings {
        language: Language::English,
        on_game_start: OnGameStart::Minimize,
    };
    let spanish_and_closed = LauncherSettings {
        language: Language::Spanish,
        on_game_start: OnGameStart::Close,
    };

    let subject = make();
    assert_eq!(subject.store.load(), Ok(None));
    assert_eq!(subject.store.save(&english_and_minimized), Ok(()));
    assert_eq!(subject.store.load(), Ok(Some(english_and_minimized)));
    assert_eq!(subject.store.save(&spanish_and_closed), Ok(()));
    assert_eq!(subject.store.load(), Ok(Some(spanish_and_closed)));

    let corrupt = make();
    (corrupt.plant)(Damage::Corrupt);
    assert_eq!(corrupt.store.load(), Err(SettingsStoreError::Corrupt));
    assert_eq!(
        corrupt.store.save(&spanish_and_closed),
        Ok(()),
        "saving repairs it"
    );
    assert_eq!(corrupt.store.load(), Ok(Some(spanish_and_closed)));

    // A newer launcher may keep more settings there: never overwrite them.
    let newer = make();
    (newer.plant)(Damage::NewerSchema);
    let refusal = SettingsStoreError::UnsupportedSchema {
        version: super::NEWER_SCHEMA,
    };
    assert_eq!(newer.store.load(), Err(refusal));
    assert_eq!(newer.store.save(&english_and_minimized), Err(refusal));
    assert_eq!(newer.store.load(), Err(refusal), "still untouched");
}
