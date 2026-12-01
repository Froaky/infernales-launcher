use launcher_app::testing::{
    FixedHardwareProbe, FixedSystemMemory, InMemoryGameOptions, InMemoryHardwareCorrections,
    InMemoryInstances, InMemoryTuningBackups, store_contract::sample_instance,
};
use launcher_app::usecases::{DetectHardware, RecommendTuning, TuningPorts};
use launcher_domain::instance::{Instance, InstanceId, Loader};
use launcher_domain::launch::{JvmArguments, Memory};
use launcher_domain::loader::LoaderVersion;
use serde_json::json;

use super::*;

fn fabric_instance() -> Instance {
    Instance {
        memory: Memory::default(),
        jvm_arguments: JvmArguments::default(),
        loader: Loader::Fabric {
            loader_version: LoaderVersion::parse("0.20.1").unwrap(),
        },
        ..sample_instance(1)
    }
}

fn report_of_a_medium_computer() -> TuningReport {
    let instances = InMemoryInstances::with([fabric_instance()]);
    let options = InMemoryGameOptions::new();
    let backups = InMemoryTuningBackups::over(&instances, &options);
    let corrections = InMemoryHardwareCorrections::new();
    let probe = FixedHardwareProbe::of(HardwareProfile {
        cpu_threads: Some(12),
        gpu_names: vec!["NVIDIA GeForce RTX 3060".to_owned()],
        ..HardwareProfile::default()
    });
    let ports = TuningPorts {
        instances: &instances,
        options: &options,
        backups: &backups,
        hardware: DetectHardware::new(probe, FixedSystemMemory::of(16_384), &corrections),
    };
    RecommendTuning::new(ports)
        .execute(&InstanceId::from_bits(1))
        .unwrap()
}

#[test]
fn a_report_uses_the_documented_names() {
    let json = serde_json::to_value(TuningReportDto::from(&report_of_a_medium_computer())).unwrap();

    assert_eq!(json["tier"], "medium");
    assert_eq!(json["last_backup"], serde_json::Value::Null);
    assert_eq!(json["hardware"]["memory_mb"], 16_384);
    assert_eq!(
        json["hardware"]["gpu_names"],
        json!(["NVIDIA GeForce RTX 3060"])
    );
    assert_eq!(json["factors"][0]["subject"], "gpu");
    assert_eq!(json["factors"][0]["reason"]["key"], "tuning.tier.gpu_mid");
    assert_eq!(
        json["factors"][0]["reason"]["params"],
        json!({ "gpu": "NVIDIA GeForce RTX 3060" })
    );
    let settings: Vec<&str> = json["recommendations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["setting"].as_str().unwrap())
        .collect();
    assert_eq!(
        settings,
        [
            "memory",
            "jvm_arguments",
            "render_distance",
            "max_fps",
            "particles",
            "graphics_mode",
            "performance_mods"
        ]
    );
}

#[test]
fn a_row_shows_current_recommended_and_whether_it_changes_something() {
    let json = serde_json::to_value(TuningReportDto::from(&report_of_a_medium_computer())).unwrap();
    let row = |setting: &str| {
        json["recommendations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["setting"] == setting)
            .unwrap()
            .clone()
    };

    assert_eq!(
        row("memory"),
        json!({
            "setting": "memory",
            "current": { "kind": "megabytes", "value": 2048 },
            "recommended": { "kind": "megabytes", "value": 4096 },
            "reason": { "key": "tuning.reason.memory.medium", "params": {} },
            "is_applicable": true,
            "is_change": true
        })
    );
    // No options.txt yet: no current value, but the row can still be applied.
    assert_eq!(row("render_distance")["current"], serde_json::Value::Null);
    assert_eq!(
        row("graphics_mode")["recommended"],
        json!({ "kind": "graphics", "value": "fancy" })
    );
    assert_eq!(
        row("particles")["recommended"],
        json!({ "kind": "particles", "value": "all" })
    );
    assert_eq!(
        row("performance_mods")["recommended"],
        json!({ "kind": "mod_recipe", "value": "smooth-performance" })
    );
    assert_eq!(row("performance_mods")["is_applicable"], true);
    assert_eq!(row("jvm_arguments")["recommended"]["kind"], "jvm_arguments");
}

#[test]
fn the_interface_names_the_rows_it_ticked_and_an_unknown_one_is_refused() {
    let ticked: Vec<SettingDto> =
        serde_json::from_value(json!(["memory", "render_distance", "performance_mods"])).unwrap();

    assert_eq!(
        ticked.into_iter().map(Setting::from).collect::<Vec<_>>(),
        [
            Setting::Memory,
            Setting::RenderDistance,
            Setting::PerformanceMods
        ]
    );
    assert!(serde_json::from_value::<Vec<SettingDto>>(json!(["fov"])).is_err());
}

#[test]
fn a_correction_with_only_some_parts_is_accepted() {
    let correction: HardwareDto = serde_json::from_value(json!({
        "cpu_name": null, "cpu_threads": null, "memory_mb": 16384,
        "gpu_names": ["NVIDIA GeForce RTX 3060"], "disk": "ssd",
        "screen": { "width": 1920, "height": 1080 }
    }))
    .unwrap();

    let profile = HardwareProfile::from(correction.clone());

    assert_eq!(profile.memory_mb, Some(16_384));
    assert_eq!(profile.disk, Some(DiskKind::Ssd));
    assert_eq!(profile.screen.map(|screen| screen.width), Some(1920));
    assert_eq!(HardwareDto::from(&profile), correction);
}

#[test]
fn what_applying_did_is_reported_with_the_copy_and_the_recipe_to_offer() {
    let applied = TuningApplied {
        settings: vec![Setting::Memory, Setting::MaxFps],
        backup: Some(TuningBackup {
            taken_at: launcher_domain::instance::Timestamp::from_unix_seconds(1_764_000_000),
        }),
        mod_recipe: Some("smooth-performance"),
    };

    assert_eq!(
        serde_json::to_value(TuningAppliedDto::from(&applied)).unwrap(),
        json!({
            "settings": ["memory", "max_fps"],
            "backup": { "taken_at": 1_764_000_000 },
            "mod_recipe": "smooth-performance"
        })
    );
}
