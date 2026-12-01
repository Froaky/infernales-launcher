use super::*;
use crate::hardware::HardwareProfile;
use crate::launch::{JvmArguments, Memory};
use crate::loader::LoaderKind;

fn computer(threads: u16, memory_mb: u32, gpu: &str) -> HardwareProfile {
    HardwareProfile {
        cpu_threads: Some(threads),
        memory_mb: Some(memory_mb),
        gpu_names: vec![gpu.to_owned()],
        ..HardwareProfile::default()
    }
}

fn basic_pc() -> HardwareProfile {
    computer(4, 8000, "Intel(R) UHD Graphics 620")
}

fn medium_pc() -> HardwareProfile {
    computer(12, 16_000, "NVIDIA GeForce RTX 3060")
}

fn high_pc() -> HardwareProfile {
    computer(24, 32_000, "NVIDIA GeForce RTX 4080")
}

struct Instance {
    memory: Memory,
    arguments: JvmArguments,
    options: GameOptions,
    loader: LoaderKind,
}

impl Instance {
    /// A new instance: the default memory, no arguments, no `options.txt` yet, no mods.
    fn fresh() -> Self {
        Self {
            memory: Memory::default(),
            arguments: JvmArguments::default(),
            options: GameOptions::default(),
            loader: LoaderKind::Vanilla,
        }
    }

    fn plan_for(&self, hardware: &HardwareProfile) -> TuningPlan {
        build_plan(
            hardware,
            &CurrentSettings {
                memory: self.memory,
                jvm_arguments: &self.arguments,
                options: &self.options,
                loader: self.loader,
            },
        )
    }
}

fn recommended(plan: &TuningPlan, setting: Setting) -> SettingValue {
    plan.recommendation(setting)
        .unwrap_or_else(|| panic!("no row for {setting:?}"))
        .recommended
        .clone()
}

fn reason_key(plan: &TuningPlan, setting: Setting) -> &'static str {
    plan.recommendation(setting)
        .unwrap_or_else(|| panic!("no row for {setting:?}"))
        .reason
        .key
}

#[test]
fn a_basic_computer_gets_the_lightest_configuration() {
    let plan = Instance::fresh().plan_for(&basic_pc());

    assert_eq!(plan.assessment.tier, PcTier::Basic);
    assert_eq!(
        recommended(&plan, Setting::Memory),
        SettingValue::Megabytes(2048)
    );
    assert_eq!(
        recommended(&plan, Setting::RenderDistance),
        SettingValue::Chunks(8)
    );
    assert_eq!(
        recommended(&plan, Setting::MaxFps),
        SettingValue::FramesPerSecond(60)
    );
    assert_eq!(
        recommended(&plan, Setting::Particles),
        SettingValue::Particles(ParticlesLevel::Decreased)
    );
    assert_eq!(
        recommended(&plan, Setting::GraphicsMode),
        SettingValue::Graphics(GraphicsMode::Fast)
    );
    assert_eq!(
        reason_key(&plan, Setting::Memory),
        "tuning.reason.memory.basic"
    );
}

#[test]
fn a_medium_computer_gets_the_games_own_defaults_with_more_memory() {
    let plan = Instance::fresh().plan_for(&medium_pc());

    assert_eq!(plan.assessment.tier, PcTier::Medium);
    assert_eq!(
        recommended(&plan, Setting::Memory),
        SettingValue::Megabytes(4096)
    );
    assert_eq!(
        recommended(&plan, Setting::RenderDistance),
        SettingValue::Chunks(12)
    );
    assert_eq!(
        recommended(&plan, Setting::MaxFps),
        SettingValue::FramesPerSecond(120)
    );
    assert_eq!(
        recommended(&plan, Setting::Particles),
        SettingValue::Particles(ParticlesLevel::All)
    );
    assert_eq!(
        recommended(&plan, Setting::GraphicsMode),
        SettingValue::Graphics(GraphicsMode::Fancy)
    );
}

#[test]
fn a_high_computer_gets_a_long_render_distance_and_no_frame_limit() {
    let plan = Instance::fresh().plan_for(&high_pc());

    assert_eq!(plan.assessment.tier, PcTier::High);
    assert_eq!(
        recommended(&plan, Setting::Memory),
        SettingValue::Megabytes(6144)
    );
    assert_eq!(
        recommended(&plan, Setting::RenderDistance),
        SettingValue::Chunks(16)
    );
    assert_eq!(
        recommended(&plan, Setting::MaxFps),
        SettingValue::FramesPerSecond(UNLIMITED_FPS)
    );
}

#[test]
fn an_unknown_graphics_adapter_gets_conservative_values_even_with_plenty_of_memory() {
    let plan = Instance::fresh().plan_for(&computer(16, 32_000, "Mystery Graphics 9000"));

    assert_eq!(plan.assessment.tier, PcTier::Basic);
    assert_eq!(
        recommended(&plan, Setting::RenderDistance),
        SettingValue::Chunks(8)
    );
    assert_eq!(
        plan.assessment.factors[0].reason.key,
        "tuning.tier.gpu_unrecognised"
    );
    assert_eq!(
        plan.assessment.factors[0].reason.params,
        [("gpu", "Mystery Graphics 9000".to_owned())]
    );
}

#[test]
fn a_computer_that_could_not_be_read_at_all_is_basic() {
    let plan = Instance::fresh().plan_for(&HardwareProfile::default());

    assert_eq!(plan.assessment.tier, PcTier::Basic);
    assert_eq!(
        recommended(&plan, Setting::Memory),
        SettingValue::Megabytes(2048)
    );
    assert_eq!(
        reason_key(&plan, Setting::Memory),
        "tuning.reason.memory.unknown_ram"
    );
    let keys: Vec<&str> = plan
        .assessment
        .factors
        .iter()
        .map(|factor| factor.reason.key)
        .collect();
    assert_eq!(
        keys,
        [
            "tuning.tier.gpu_unknown",
            "tuning.tier.memory_unknown",
            "tuning.tier.cores_unknown"
        ]
    );
}

#[test]
fn the_weakest_known_part_decides_the_class() {
    let tier = |threads, memory_mb, gpu: &str| assess(&computer(threads, memory_mb, gpu)).tier;
    let rtx = "NVIDIA GeForce RTX 4080";

    assert_eq!(tier(16, 32_000, rtx), PcTier::High);
    assert_eq!(tier(16, 8_000, rtx), PcTier::Medium, "8 GB limits it");
    assert_eq!(tier(16, 4_000, rtx), PcTier::Basic, "4 GB limits it");
    assert_eq!(tier(6, 32_000, rtx), PcTier::Medium, "6 threads limit it");
    assert_eq!(tier(2, 32_000, rtx), PcTier::Basic, "2 threads limit it");
    assert_eq!(tier(16, 32_000, "NVIDIA GeForce GTX 1050"), PcTier::Basic);
}

#[test]
fn the_class_changes_exactly_at_the_documented_limits() {
    let tier =
        |threads, memory_mb| assess(&computer(threads, memory_mb, "NVIDIA GeForce RTX 4080")).tier;

    assert_eq!(tier(16, 6 * 1024 - 1), PcTier::Basic);
    assert_eq!(tier(16, 6 * 1024), PcTier::Medium);
    assert_eq!(tier(16, 11 * 1024 - 1), PcTier::Medium);
    assert_eq!(tier(16, 11 * 1024), PcTier::High);
    assert_eq!(tier(3, 32_000), PcTier::Basic);
    assert_eq!(tier(4, 32_000), PcTier::Medium);
    assert_eq!(tier(7, 32_000), PcTier::Medium);
    assert_eq!(tier(8, 32_000), PcTier::High);
}

#[test]
fn a_laptop_with_two_adapters_is_judged_by_the_better_one() {
    let mut laptop = computer(12, 16_000, "Intel(R) UHD Graphics 620");
    laptop
        .gpu_names
        .push("NVIDIA GeForce RTX 3060 Laptop GPU".to_owned());

    assert_eq!(assess(&laptop).tier, PcTier::Medium);
}

#[test]
fn every_factor_explains_itself_with_the_values_it_read() {
    let assessment = assess(&medium_pc());

    let lines: Vec<_> = assessment
        .factors
        .iter()
        .map(|factor| (factor.reason.key, factor.reason.params.clone()))
        .collect();
    assert_eq!(
        lines,
        [
            (
                "tuning.tier.gpu_mid",
                vec![("gpu", "NVIDIA GeForce RTX 3060".to_owned())]
            ),
            (
                "tuning.tier.memory_high",
                vec![("memory_gb", "16".to_owned())]
            ),
            ("tuning.tier.cores_high", vec![("threads", "12".to_owned())]),
        ]
    );
}

#[test]
fn memory_never_goes_over_what_the_computer_advises() {
    // Plenty for a high class, but half of 11.5 GB is less than the 6 GB the class asks for.
    let plan = Instance::fresh().plan_for(&computer(16, 11_500, "NVIDIA GeForce RTX 4080"));

    assert_eq!(plan.assessment.tier, PcTier::High);
    assert_eq!(
        recommended(&plan, Setting::Memory),
        SettingValue::Megabytes(5632)
    );
    assert_eq!(
        reason_key(&plan, Setting::Memory),
        "tuning.reason.memory.limited_by_ram"
    );
}

#[test]
fn rows_come_in_the_order_of_the_settings() {
    let plan = Instance::fresh().plan_for(&medium_pc());

    let settings: Vec<Setting> = plan.recommendations.iter().map(|row| row.setting).collect();
    assert_eq!(settings, Setting::ALL);
}

#[test]
fn a_row_shows_the_current_value_next_to_the_recommended_one() {
    let mut instance = Instance::fresh();
    instance.memory = Memory::with_maximum(8192).unwrap();
    instance.options = GameOptions::from_pairs([
        ("renderDistance", "32"),
        ("maxFps", "260"),
        ("particles", "2"),
        ("graphicsMode", "2"),
    ]);

    let plan = instance.plan_for(&basic_pc());

    let current = |setting| {
        plan.recommendation(setting)
            .and_then(|row| row.current.clone())
    };
    assert_eq!(
        current(Setting::Memory),
        Some(SettingValue::Megabytes(8192))
    );
    assert_eq!(
        current(Setting::RenderDistance),
        Some(SettingValue::Chunks(32))
    );
    assert_eq!(
        current(Setting::MaxFps),
        Some(SettingValue::FramesPerSecond(260))
    );
    assert_eq!(
        current(Setting::Particles),
        Some(SettingValue::Particles(ParticlesLevel::Minimal))
    );
    assert_eq!(
        current(Setting::GraphicsMode),
        Some(SettingValue::Graphics(GraphicsMode::Fabulous))
    );
}

#[test]
fn a_key_the_game_has_not_written_has_no_current_value_but_still_has_a_row() {
    let plan = Instance::fresh().plan_for(&basic_pc());

    let row = plan.recommendation(Setting::RenderDistance).unwrap();
    assert_eq!(row.current, None);
    assert!(row.is_change());
}

#[test]
fn a_value_this_launcher_does_not_understand_is_not_overwritten() {
    // Newer versions of the game may write a name where older ones wrote a number.
    let mut instance = Instance::fresh();
    instance.options =
        GameOptions::from_pairs([("particles", "\"all\""), ("renderDistance", "far")]);

    let plan = instance.plan_for(&basic_pc());

    assert!(plan.recommendation(Setting::Particles).is_none());
    assert!(plan.recommendation(Setting::RenderDistance).is_none());
    assert!(plan.recommendation(Setting::MaxFps).is_some());
}

#[test]
fn mods_are_only_applicable_with_a_mod_loader() {
    let mut instance = Instance::fresh();
    let vanilla = instance.plan_for(&basic_pc());
    instance.loader = LoaderKind::Fabric;
    let modded = instance.plan_for(&basic_pc());

    let mods = |plan: &TuningPlan| {
        plan.recommendation(Setting::PerformanceMods)
            .cloned()
            .unwrap()
    };
    assert!(!mods(&vanilla).is_applicable);
    assert!(!mods(&vanilla).is_change());
    assert!(mods(&modded).is_applicable);
    assert!(mods(&modded).is_change());
    assert_eq!(
        mods(&modded).recommended,
        SettingValue::ModRecipe(PERFORMANCE_RECIPE)
    );
    assert_eq!(
        mods(&modded).reason.key,
        "tuning.reason.performance_mods.basic"
    );
}

#[test]
fn the_jvm_row_keeps_what_the_player_has_and_adds_the_rest() {
    let mut instance = Instance::fresh();
    instance.arguments = JvmArguments::parse(["-Dname=a b"]).unwrap();

    let plan = instance.plan_for(&medium_pc());

    let SettingValue::JvmArguments(arguments) = recommended(&plan, Setting::JvmArguments) else {
        panic!("not a list of arguments");
    };
    assert_eq!(arguments[0], "-Dname=a b");
    assert!(arguments.contains(&"-XX:+UseG1GC".to_owned()));
}

#[test]
fn choosing_rows_gives_the_exact_changes_to_write() {
    let mut instance = Instance::fresh();
    instance.loader = LoaderKind::Fabric;
    let plan = instance.plan_for(&basic_pc());

    let changes = TuningChanges::select(
        &plan,
        &[
            Setting::Memory,
            Setting::RenderDistance,
            Setting::GraphicsMode,
            Setting::PerformanceMods,
        ],
    )
    .unwrap();

    assert_eq!(
        changes.memory, None,
        "2048 is what the instance already has"
    );
    assert_eq!(
        changes.options,
        [
            OptionChange {
                key: OptionKey::RenderDistance,
                value: "8".to_owned()
            },
            OptionChange {
                key: OptionKey::GraphicsMode,
                value: "0".to_owned()
            },
        ]
    );
    assert_eq!(changes.mod_recipe, Some(PERFORMANCE_RECIPE));
    assert_eq!(
        changes.settings,
        [Setting::RenderDistance, Setting::GraphicsMode],
        "mods are offered, never written"
    );
    assert!(!changes.changes_the_instance());
}

#[test]
fn only_the_ticked_rows_are_included() {
    let plan = Instance::fresh().plan_for(&high_pc());

    let changes = TuningChanges::select(&plan, &[Setting::Memory, Setting::JvmArguments]).unwrap();

    assert_eq!(changes.memory, Some(Memory::with_maximum(6144).unwrap()));
    assert!(changes.jvm_arguments.is_some());
    assert_eq!(changes.options, []);
    assert!(changes.changes_the_instance());
    assert!(TuningChanges::select(&plan, &[]).unwrap().writes_nothing());
}

#[test]
fn a_plan_made_after_applying_has_nothing_left_to_change() {
    let hardware = medium_pc();
    let first = Instance::fresh().plan_for(&hardware);
    let changes = TuningChanges::select(&first, &Setting::ALL).unwrap();
    let mut instance = Instance::fresh();
    instance.memory = changes.memory.unwrap();
    instance.arguments = changes.jvm_arguments.unwrap();
    let written: Vec<(&str, &str)> = changes
        .options
        .iter()
        .map(|change| (change.key.name(), change.value.as_str()))
        .collect();
    instance.options = GameOptions::from_pairs(written);

    let second = TuningChanges::select(&instance.plan_for(&hardware), &Setting::ALL).unwrap();

    assert!(second.writes_nothing(), "{second:?}");
}

#[test]
fn settings_have_stable_codes() {
    for setting in Setting::ALL {
        assert_eq!(Setting::from_code(setting.code()), Some(setting));
    }
    assert_eq!(Setting::from_code("nope"), None);
}

#[test]
fn option_keys_use_the_names_of_the_game() {
    let names: Vec<&str> = OptionKey::ALL.iter().map(|key| key.name()).collect();
    assert_eq!(
        names,
        ["renderDistance", "maxFps", "particles", "graphicsMode"]
    );
    assert_eq!(OptionKey::from_name("lang"), None);
}

#[test]
fn the_last_value_of_a_repeated_key_wins() {
    let options = GameOptions::from_pairs([("maxFps", "30"), ("maxFps", "60")]);

    assert_eq!(options.get(OptionKey::MaxFps), Some("60"));
}
