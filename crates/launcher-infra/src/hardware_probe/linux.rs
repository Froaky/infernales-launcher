//! Linux: `/proc/cpuinfo`, `lspci -mm` and `/sys/block`. Compiles on Linux, **not run on a real
//! machine yet**: the parsers are tested against saved outputs (`parse.rs`).
//!
//! `lspci` is run by absolute path from the places distributions install it; when it is in none of
//! them the adapters are simply unknown. The disk is judged from the `rotational` flag of each
//! physical block device.

use std::path::{Path, PathBuf};

use launcher_domain::hardware::HardwareProfile;

use super::parse::{cpuinfo_model_name, disk_kind, lspci_adapters};
use super::{logical_cores, run_text};

const CPUINFO: &str = "/proc/cpuinfo";
const BLOCK_DEVICES: &str = "/sys/block";
const LSPCI_PLACES: [&str; 3] = ["/usr/bin/lspci", "/usr/sbin/lspci", "/sbin/lspci"];
/// Block devices that are not a disk: loop, RAM, compressed RAM, device mapper and optical drives.
const NOT_DISKS: [&str; 5] = ["loop", "ram", "zram", "dm-", "sr"];

pub(super) fn read() -> HardwareProfile {
    HardwareProfile {
        cpu_name: std::fs::read_to_string(CPUINFO)
            .ok()
            .and_then(|text| cpuinfo_model_name(&text)),
        cpu_threads: logical_cores(),
        gpu_names: adapters(),
        disk: disk_kind(&rotational_flags(Path::new(BLOCK_DEVICES))),
        ..HardwareProfile::default()
    }
}

fn adapters() -> Vec<String> {
    LSPCI_PLACES
        .iter()
        .map(PathBuf::from)
        .find(|program| program.is_file())
        .and_then(|program| run_text(&program, &["-mm"]))
        .map(|text| lspci_adapters(&text))
        .unwrap_or_default()
}

/// Whether each physical block device under `folder` spins.
fn rotational_flags(folder: &Path) -> Vec<bool> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter(|entry| {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            !NOT_DISKS.iter().any(|prefix| name.starts_with(prefix))
        })
        .filter_map(|entry| std::fs::read_to_string(entry.path().join("queue/rotational")).ok())
        .map(|flag| flag.trim() == "1")
        .collect()
}
