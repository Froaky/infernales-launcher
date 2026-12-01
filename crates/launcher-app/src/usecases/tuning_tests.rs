use launcher_domain::hardware::HardwareProfile;
use launcher_domain::instance::{Instance, InstanceId, Loader};
use launcher_domain::launch::{JvmArguments, Memory};
use launcher_domain::loader::LoaderVersion;
use launcher_domain::tuning::{
    GraphicsMode, OptionKey, PERFORMANCE_RECIPE, ParticlesLevel, PcTier, Setting, SettingValue,
};

use super::*;
use crate::activity::{Busy, InstanceActivity};
use crate::ports::{
    GameOptionsStore, HardwareCorrectionError, HardwareCorrectionStore, InstanceRepository,
    TuningBackupError,
};
use crate::testing::store_contract::{Damage, sample_instance};
use crate::testing::{
    FixedHardwareProbe, FixedSystemMemory, FixedWallClock, InMemoryGameOptions,
    InMemoryHardwareCorrections, InMemoryInstances, InMemoryTuningBackups,
};

fn id() -> InstanceId {
    InstanceId::from_bits(1)
}

/// A fresh instance: default memory, no extra arguments, no mods loader.
fn fresh_instance() -> Instance {
    Instance {
        memory: Memory::default(),
        jvm_arguments: JvmArguments::default(),
        loader: Loader::Vanilla,
        ..sample_instance(1)
    }
}

struct World {
    instances: InMemoryInstances,
    options: InMemoryGameOptions,
    corrections: InMemoryHardwareCorrections,
    clock: FixedWallClock,
    activity: InstanceActivity,
}

impl World {
    fn with(instance: Instance) -> Self {
        Self {
            instances: InMemoryInstances::with([instance]),
            options: InMemoryGameOptions::new(),
            corrections: InMemoryHardwareCorrections::new(),
            clock: FixedWallClock::at(1_000),
            activity: InstanceActivity::new(),
        }
    }

    fn new() -> Self {
        Self::with(fresh_instance())
    }

    fn backups(&self) -> InMemoryTuningBackups<'_> {
        InMemoryTuningBackups::over(&self.instances, &self.options)
    }

    fn ports<'a>(
        &'a self,
        backups: &'a InMemoryTuningBackups<'a>,
        computer: &Computer,
    ) -> TuningPorts<
        &'a InMemoryInstances,
        &'a InMemoryGameOptions,
        &'a InMemoryTuningBackups<'a>,
        FixedHardwareProbe,
        FixedSystemMemory,
        &'a InMemoryHardwareCorrections,
    > {
        TuningPorts {
            instances: &self.instances,
            options: &self.options,
            backups,
            hardware: DetectHardware::new(
                FixedHardwareProbe::of(computer.profile.clone()),
                computer.memory,
                &self.corrections,
            ),
        }
    }

    fn apply<'a>(
        &'a self,
        backups: &'a InMemoryTuningBackups<'a>,
        computer: &Computer,
    ) -> ApplyTuning<
        &'a InMemoryInstances,
        &'a InMemoryGameOptions,
        &'a InMemoryTuningBackups<'a>,
        FixedHardwareProbe,
        FixedSystemMemory,
        &'a InMemoryHardwareCorrections,
        &'a FixedWallClock,
    > {
        ApplyTuning::new(
            self.ports(backups, computer),
            &self.clock,
            self.activity.clone(),
        )
    }

    fn recommend<'a>(
        &'a self,
        backups: &'a InMemoryTuningBackups<'a>,
        computer: &Computer,
    ) -> RecommendTuning<
        &'a InMemoryInstances,
        &'a InMemoryGameOptions,
        &'a InMemoryTuningBackups<'a>,
        FixedHardwareProbe,
        FixedSystemMemory,
        &'a InMemoryHardwareCorrections,
    > {
        RecommendTuning::new(self.ports(backups, computer))
    }
}

struct Computer {
    profile: HardwareProfile,
    memory: FixedSystemMemory,
}

fn computer(threads: u16, memory_mb: u32, gpu: &str) -> Computer {
    Computer {
        profile: HardwareProfile {
            cpu_threads: Some(threads),
            gpu_names: vec![gpu.to_owned()],
            ..HardwareProfile::default()
        },
        memory: FixedSystemMemory::of(memory_mb),
    }
}

fn basic_pc() -> Computer {
    computer(4, 8192, "Intel(R) UHD Graphics 620")
}

fn medium_pc() -> Computer {
    computer(12, 16_384, "NVIDIA GeForce RTX 3060")
}

fn high_pc() -> Computer {
    computer(24, 32_768, "NVIDIA GeForce RTX 4080")
}

fn fabric_instance() -> Instance {
    Instance {
        loader: Loader::Fabric {
            loader_version: LoaderVersion::parse("0.20.1").unwrap(),
        },
        ..fresh_instance()
    }
}

#[test]
fn detecting_puts_the_memory_the_corrections_and_the_probe_together() {
    let corrections = InMemoryHardwareCorrections::holding(HardwareProfile {
        gpu_names: vec!["NVIDIA GeForce RTX 3060".to_owned()],
        ..HardwareProfile::default()
    });
    let probe = FixedHardwareProbe::of(HardwareProfile {
        cpu_threads: Some(8),
        gpu_names: vec!["Intel(R) UHD Graphics 620".to_owned()],
        ..HardwareProfile::default()
    });

    let report = DetectHardware::new(probe, FixedSystemMemory::of(16_384), &corrections).execute();

    assert_eq!(report.detected.memory_mb, Some(16_384));
    assert_eq!(report.detected.gpu_names, ["Intel(R) UHD Graphics 620"]);
    assert_eq!(report.corrections.gpu_names, ["NVIDIA GeForce RTX 3060"]);
    assert_eq!(report.effective.gpu_names, ["NVIDIA GeForce RTX 3060"]);
    assert_eq!(report.effective.cpu_threads, Some(8));
    assert_eq!(report.effective.memory_mb, Some(16_384));
}

#[test]
fn detecting_never_fails_when_nothing_can_be_read_or_the_corrections_are_damaged() {
    let corrections = InMemoryHardwareCorrections::new();
    corrections.plant(Damage::Corrupt);

    let report = DetectHardware::new(
        FixedHardwareProbe::unreadable(),
        FixedSystemMemory::unknown(),
        &corrections,
    )
    .execute();

    assert!(report.detected.is_empty());
    assert!(report.effective.is_empty());
}

#[test]
fn a_correction_is_checked_saved_and_used_from_then_on() {
    let corrections = InMemoryHardwareCorrections::new();
    let correct = CorrectHardware::new(&corrections);

    assert_eq!(
        correct.execute(HardwareProfile {
            cpu_threads: Some(0),
            ..HardwareProfile::default()
        }),
        Err(CorrectHardwareError::Invalid(
            launcher_domain::hardware::InvalidHardware::Cores
        ))
    );
    assert_eq!(corrections.load(), Ok(None), "nothing was saved");

    let typed = HardwareProfile {
        gpu_names: vec!["  NVIDIA GeForce RTX 3060 ".to_owned()],
        ..HardwareProfile::default()
    };
    assert_eq!(correct.execute(typed), Ok(()));

    let report = DetectHardware::new(
        FixedHardwareProbe::of(basic_pc().profile),
        FixedSystemMemory::of(8192),
        &corrections,
    )
    .execute();
    assert_eq!(report.effective.gpu_names, ["NVIDIA GeForce RTX 3060"]);
}

#[test]
fn a_correction_is_not_saved_over_a_file_of_a_newer_launcher() {
    let corrections = InMemoryHardwareCorrections::new();
    corrections.plant(Damage::NewerSchema);

    let result = CorrectHardware::new(&corrections).execute(HardwareProfile::default());

    assert!(matches!(
        result,
        Err(CorrectHardwareError::Store(
            HardwareCorrectionError::UnsupportedSchema { .. }
        ))
    ));
}

#[test]
fn recommends_by_the_class_of_the_computer_and_shows_the_current_values() {
    let world = World::new();
    let backups = world.backups();

    let report = world
        .recommend(&backups, &medium_pc())
        .execute(&id())
        .unwrap();

    assert_eq!(report.plan.assessment.tier, PcTier::Medium);
    assert_eq!(report.hardware.memory_mb, Some(16_384));
    assert_eq!(report.last_backup, None);
    let memory = report.plan.recommendation(Setting::Memory).unwrap();
    assert_eq!(memory.current, Some(SettingValue::Megabytes(2048)));
    assert_eq!(memory.recommended, SettingValue::Megabytes(4096));
}

#[test]
fn recommending_fails_for_an_instance_that_does_not_exist() {
    let world = World::new();
    let backups = world.backups();

    let result = world
        .recommend(&backups, &medium_pc())
        .execute(&InstanceId::from_bits(9));

    assert_eq!(
        result.unwrap_err(),
        TuningError::Instance(crate::ports::InstanceStoreError::NotFound)
    );
}

#[test]
fn recommending_fails_when_options_txt_is_not_text() {
    let world = World::new();
    world.options.plant_unreadable(&id());
    let backups = world.backups();

    let result = world.recommend(&backups, &medium_pc()).execute(&id());

    assert_eq!(
        result.unwrap_err(),
        TuningError::Options(crate::ports::GameOptionsError::Unreadable)
    );
}

#[test]
fn applying_changes_only_the_ticked_rows() {
    let world = World::new();
    let backups = world.backups();

    let applied = world
        .apply(&backups, &basic_pc())
        .execute(&id(), &[Setting::RenderDistance, Setting::GraphicsMode])
        .unwrap();

    assert_eq!(
        applied.settings,
        [Setting::RenderDistance, Setting::GraphicsMode]
    );
    assert_eq!(applied.mod_recipe, None);
    let options = world.options.read(&id()).unwrap().unwrap();
    assert_eq!(options.get(OptionKey::RenderDistance), Some("8"));
    assert_eq!(options.get(OptionKey::GraphicsMode), Some("0"));
    assert_eq!(options.get(OptionKey::MaxFps), None, "not ticked");
    assert_eq!(
        world.instances.get(&id()),
        Ok(fresh_instance()),
        "instance.json untouched"
    );
}

#[test]
fn applying_writes_the_memory_and_the_arguments_into_the_instance() {
    let world = World::new();
    let backups = world.backups();

    let applied = world
        .apply(&backups, &high_pc())
        .execute(&id(), &[Setting::Memory, Setting::JvmArguments])
        .unwrap();

    assert_eq!(applied.settings, [Setting::Memory, Setting::JvmArguments]);
    let instance = world.instances.get(&id()).unwrap();
    assert_eq!(instance.memory.maximum_mb(), 6144);
    assert!(
        instance
            .jvm_arguments
            .as_slice()
            .contains(&"-XX:+UseG1GC".to_owned())
    );
    assert_eq!(instance.display, fresh_instance().display);
    assert_eq!(
        world.options.read(&id()),
        Ok(None),
        "no options.txt was invented"
    );
}

#[test]
fn applying_everything_and_undoing_gives_back_the_exact_files() {
    for options_before in [
        None,
        Some([
            (OptionKey::RenderDistance, "32"),
            (OptionKey::MaxFps, "260"),
        ]),
    ] {
        let world = World::new();
        if let Some(values) = options_before {
            world.options.seed(&id(), &values);
        }
        let backups = world.backups();
        let before = (world.instances.get(&id()), world.options.snapshot(&id()));

        let applied = world
            .apply(&backups, &medium_pc())
            .execute(&id(), &Setting::ALL)
            .unwrap();
        assert_ne!(
            (world.instances.get(&id()), world.options.snapshot(&id())),
            before
        );
        let undone = UndoTuning::new(&backups, world.activity.clone())
            .execute(&id())
            .unwrap();

        assert_eq!(Some(undone), applied.backup);
        assert_eq!(
            (world.instances.get(&id()), world.options.snapshot(&id())),
            before,
            "{options_before:?}"
        );
    }
}

#[test]
fn the_copy_is_dated_with_the_moment_of_applying() {
    let world = World::new();
    world.clock.set(1_764_000_123);
    let backups = world.backups();

    let applied = world
        .apply(&backups, &medium_pc())
        .execute(&id(), &[Setting::Memory])
        .unwrap();

    assert_eq!(
        applied.backup.unwrap().taken_at.unix_seconds(),
        1_764_000_123
    );
    let report = world
        .recommend(&backups, &medium_pc())
        .execute(&id())
        .unwrap();
    assert_eq!(report.last_backup, applied.backup);
}

#[test]
fn applying_twice_does_nothing_the_second_time_and_makes_no_copy() {
    let world = World::new();
    let backups = world.backups();
    let apply = world.apply(&backups, &medium_pc());
    apply.execute(&id(), &Setting::ALL).unwrap();

    let second = apply.execute(&id(), &Setting::ALL).unwrap();

    assert_eq!(second.settings, []);
    assert_eq!(second.backup, None);
    assert_eq!(backups.count(&id()), 1);
}

#[test]
fn ticking_nothing_writes_nothing() {
    let world = World::new();
    let backups = world.backups();

    let applied = world
        .apply(&backups, &medium_pc())
        .execute(&id(), &[])
        .unwrap();

    assert_eq!(applied.settings, []);
    assert_eq!(backups.count(&id()), 0);
    assert_eq!(world.options.read(&id()), Ok(None));
}

#[test]
fn ticked_mods_are_only_offered_never_installed_or_copied() {
    let world = World::with(fabric_instance());
    let backups = world.backups();

    let applied = world
        .apply(&backups, &basic_pc())
        .execute(&id(), &[Setting::PerformanceMods])
        .unwrap();

    assert_eq!(applied.mod_recipe, Some(PERFORMANCE_RECIPE));
    assert_eq!(applied.settings, []);
    assert_eq!(
        applied.backup, None,
        "nothing was written, so no copy was needed"
    );
    assert_eq!(world.instances.get(&id()), Ok(fabric_instance()));
}

#[test]
fn mods_are_not_offered_to_an_instance_without_a_loader() {
    let world = World::new();
    let backups = world.backups();

    let applied = world
        .apply(&backups, &basic_pc())
        .execute(&id(), &[Setting::PerformanceMods])
        .unwrap();

    assert_eq!(applied.mod_recipe, None);
}

#[test]
fn applying_keeps_what_the_player_already_had() {
    let mut own = fresh_instance();
    own.jvm_arguments = JvmArguments::parse(["-Dname=a b"]).unwrap();
    let world = World::with(own);
    world.options.seed(&id(), &[(OptionKey::Particles, "2")]);
    let backups = world.backups();

    world
        .apply(&backups, &medium_pc())
        .execute(&id(), &[Setting::JvmArguments, Setting::GraphicsMode])
        .unwrap();

    let instance = world.instances.get(&id()).unwrap();
    assert_eq!(instance.jvm_arguments.as_slice()[0], "-Dname=a b");
    let options = world.options.read(&id()).unwrap().unwrap();
    assert_eq!(
        options.get(OptionKey::Particles),
        Some("2"),
        "not ticked, not touched"
    );
    assert_eq!(
        options.get(OptionKey::GraphicsMode),
        Some(GraphicsMode::Fancy.option_value())
    );
    assert_ne!(ParticlesLevel::All.option_value(), "2");
}

#[test]
fn a_failed_write_puts_the_copy_back_and_leaves_no_copy() {
    let world = World::new();
    world
        .options
        .seed(&id(), &[(OptionKey::RenderDistance, "32")]);
    let backups = world.backups();
    let before = (world.instances.get(&id()), world.options.snapshot(&id()));
    world.options.fail_updates_from_now_on();

    let result = world
        .apply(&backups, &medium_pc())
        .execute(&id(), &Setting::ALL);

    assert_eq!(
        result.unwrap_err(),
        TuningError::Options(crate::ports::GameOptionsError::Storage)
    );
    assert_eq!(
        (world.instances.get(&id()), world.options.snapshot(&id())),
        before
    );
    assert_eq!(backups.count(&id()), 0);
}

#[test]
fn nothing_is_written_when_the_copy_cannot_be_made() {
    let world = World::new();
    let backups = world.backups();
    backups.fail_from_now_on();

    let result = world
        .apply(&backups, &medium_pc())
        .execute(&id(), &Setting::ALL);

    assert_eq!(
        result.unwrap_err(),
        TuningError::Backup(TuningBackupError::Storage)
    );
    assert_eq!(world.instances.get(&id()), Ok(fresh_instance()));
    assert_eq!(world.options.read(&id()), Ok(None));
}

#[test]
fn an_instance_that_installs_or_plays_is_not_changed() {
    let world = World::new();
    let backups = world.backups();
    let _operation = world.activity.start_operation(&id()).unwrap();

    let applied = world
        .apply(&backups, &medium_pc())
        .execute(&id(), &Setting::ALL);
    let undone = UndoTuning::new(&backups, world.activity.clone()).execute(&id());

    assert_eq!(
        applied.unwrap_err(),
        TuningError::Busy(Busy::OperationRunning)
    );
    assert_eq!(
        undone.unwrap_err(),
        TuningError::Busy(Busy::OperationRunning)
    );
    assert_eq!(world.instances.get(&id()), Ok(fresh_instance()));
}

#[test]
fn undoing_without_a_copy_says_so() {
    let world = World::new();
    let backups = world.backups();

    let undone = UndoTuning::new(&backups, world.activity.clone()).execute(&id());

    assert_eq!(undone.unwrap_err(), TuningError::NothingToUndo);
}

#[test]
fn each_undo_goes_back_one_change() {
    let world = World::new();
    let backups = world.backups();
    let apply = world.apply(&backups, &medium_pc());
    let undo = UndoTuning::new(&backups, world.activity.clone());
    let original = world.instances.get(&id());
    apply.execute(&id(), &[Setting::Memory]).unwrap();
    let after_first = world.instances.get(&id());
    world.clock.set(2_000);
    apply.execute(&id(), &[Setting::RenderDistance]).unwrap();

    undo.execute(&id()).unwrap();
    assert!(
        world.options.snapshot(&id()).is_none(),
        "the options are gone again"
    );
    assert_eq!(world.instances.get(&id()), after_first);
    undo.execute(&id()).unwrap();

    assert_eq!(world.instances.get(&id()), original);
    assert_eq!(undo.execute(&id()).unwrap_err(), TuningError::NothingToUndo);
}

#[test]
fn undoing_keeps_the_copy_when_it_cannot_be_restored() {
    let world = World::new();
    let backups = world.backups();
    world
        .apply(&backups, &medium_pc())
        .execute(&id(), &[Setting::Memory])
        .unwrap();
    world.instances.fail_from_now_on();

    let undone = UndoTuning::new(&backups, world.activity.clone()).execute(&id());

    assert_eq!(
        undone.unwrap_err(),
        TuningError::Backup(TuningBackupError::Storage)
    );
    assert_eq!(backups.count(&id()), 1);
}
