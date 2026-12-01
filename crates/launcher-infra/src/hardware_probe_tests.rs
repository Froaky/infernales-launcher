use launcher_app::testing::tuning_contract::check_hardware_probe_contract;
use launcher_domain::hardware::{DiskKind, Screen};

use super::*;

fn reading() -> HardwareProfile {
    HardwareProfile {
        cpu_name: Some("  Some CPU\t".to_owned()),
        cpu_threads: Some(8),
        memory_mb: Some(16_384),
        gpu_names: vec![
            " NVIDIA GeForce RTX 3060 ".to_owned(),
            "nvidia geforce rtx 3060".to_owned(),
            String::new(),
            "Intel(R) UHD Graphics".to_owned(),
        ],
        disk: Some(DiskKind::Ssd),
        screen: Some(Screen {
            width: 1920,
            height: 1080,
        }),
    }
}

#[test]
fn honours_the_probe_contract_on_this_computer() {
    check_hardware_probe_contract(&OsHardwareProbe::new());
}

#[test]
fn trims_names_lists_each_adapter_once_and_never_reports_the_memory() {
    let profile = finish(&reading());

    assert_eq!(profile.cpu_name.as_deref(), Some("Some CPU"));
    assert_eq!(
        profile.gpu_names,
        ["NVIDIA GeForce RTX 3060", "Intel(R) UHD Graphics"]
    );
    assert_eq!(profile.memory_mb, None);
    assert_eq!(profile.cpu_threads, Some(8));
    assert_eq!(profile.disk, Some(DiskKind::Ssd));
}

#[test]
fn cuts_long_names_and_keeps_only_as_many_adapters_as_a_profile_holds() {
    let long = "x".repeat(MAX_NAME_LENGTH + 50);
    let many: Vec<String> = (0..10).map(|index| format!("Adapter {index}")).collect();

    let profile = finish(&HardwareProfile {
        cpu_name: Some(long),
        gpu_names: many,
        ..HardwareProfile::default()
    });

    assert_eq!(
        profile.cpu_name.map(|name| name.chars().count()),
        Some(MAX_NAME_LENGTH)
    );
    assert_eq!(profile.gpu_names.len(), MAX_GPU_NAMES);
}

#[test]
fn drops_numbers_that_make_no_sense() {
    let profile = finish(&HardwareProfile {
        cpu_threads: Some(0),
        screen: Some(Screen {
            width: 0,
            height: 1080,
        }),
        ..HardwareProfile::default()
    });

    assert_eq!(profile.cpu_threads, None);
    assert_eq!(profile.screen, None);
    assert_eq!(
        finish(&HardwareProfile::default()),
        HardwareProfile::default()
    );
}

#[test]
fn reads_the_computer_once_and_keeps_the_answer() {
    let probe = OsHardwareProbe::new();

    assert_eq!(probe.probe(), probe.probe());
}

/// E10-07: the hardware information never leaves the computer. The modules that read, keep and
/// restore it have no way to reach the network, and this test keeps it so: none of them names a
/// network crate, the standard sockets or the HTTP transport of this crate.
#[test]
fn the_hardware_modules_cannot_reach_the_network() {
    let sources = [
        include_str!("hardware_probe.rs"),
        include_str!("hardware_probe/parse.rs"),
        include_str!("hardware_probe/windows.rs"),
        include_str!("hardware_probe/linux.rs"),
        include_str!("hardware_probe/macos.rs"),
        include_str!("hardware_store.rs"),
        include_str!("game_options.rs"),
        include_str!("tuning_backups.rs"),
    ];
    let forbidden = [
        "reqwest",
        "std::net",
        "TcpStream",
        "UdpSocket",
        "HttpTransport",
        "ReqwestTransport",
        "AllowedHosts",
        "crate::http",
        "crate::transport",
    ];

    for source in sources {
        // The module docs may say "no network"; only code and imports count.
        let code: String = source
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        for name in forbidden {
            assert!(!code.contains(name), "a hardware module uses {name}");
        }
    }
}
