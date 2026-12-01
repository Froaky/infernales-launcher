//! The total memory of the computer, read from the system when someone asks.
//!
//! No `unsafe` and no polling: Linux reads `/proc/meminfo`, macOS asks `sysctl hw.memsize`
//! (arguments as a list, never through a shell) and Windows asks the `sysinfo` crate, which is
//! the only place that calls the system API (see `docs/decisiones/0009-memoria-del-equipo.md`).
//! The answer is kept: the memory of a computer does not change while the launcher runs.

use std::sync::OnceLock;

use launcher_app::ports::SystemMemory;

const BYTES_PER_MB: u64 = 1024 * 1024;
const BYTES_PER_KIB: u64 = 1024;
/// The line of `/proc/meminfo` with the total, in kibibytes.
const MEMINFO_TOTAL: &str = "MemTotal:";
/// `sysctl` by its absolute path, so a program of the same name earlier in `PATH` is not run.
#[cfg(target_os = "macos")]
const MACOS_SYSCTL: &str = "/usr/sbin/sysctl";

/// [`SystemMemory`] over the real computer.
#[derive(Debug, Default)]
pub struct OsSystemMemory {
    total_mb: OnceLock<Option<u32>>,
}

impl OsSystemMemory {
    /// A reader that has not asked the system yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl SystemMemory for OsSystemMemory {
    fn total_mb(&self) -> Option<u32> {
        *self
            .total_mb
            .get_or_init(|| read_total_bytes().and_then(megabytes))
    }
}

/// Whole megabytes, `None` when it does not fit a `u32` (the answer was nonsense) or is zero.
fn megabytes(bytes: u64) -> Option<u32> {
    u32::try_from(bytes / BYTES_PER_MB)
        .ok()
        .filter(|megabytes| *megabytes > 0)
}

#[cfg(target_os = "linux")]
fn read_total_bytes() -> Option<u64> {
    let text = std::fs::read_to_string("/proc/meminfo").ok()?;
    parse_meminfo_total_bytes(&text)
}

#[cfg(target_os = "macos")]
fn read_total_bytes() -> Option<u64> {
    let output = std::process::Command::new(MACOS_SYSCTL)
        .args(["-n", "hw.memsize"])
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| parse_sysctl_bytes(&String::from_utf8_lossy(&output.stdout)))
        .flatten()
}

#[cfg(windows)]
fn read_total_bytes() -> Option<u64> {
    use sysinfo::{MemoryRefreshKind, RefreshKind, System};

    let only_ram = RefreshKind::nothing().with_memory(MemoryRefreshKind::nothing().with_ram());
    let bytes = System::new_with_specifics(only_ram).total_memory();
    (bytes > 0).then_some(bytes)
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn read_total_bytes() -> Option<u64> {
    None
}

/// The total of a `/proc/meminfo` text, in bytes. The line reads `MemTotal:  16318416 kB`.
#[cfg_attr(not(any(test, target_os = "linux")), allow(dead_code))]
fn parse_meminfo_total_bytes(text: &str) -> Option<u64> {
    let line = text
        .lines()
        .find_map(|line| line.strip_prefix(MEMINFO_TOTAL))?;
    let kibibytes: u64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    kibibytes.checked_mul(BYTES_PER_KIB)
}

/// The output of `sysctl -n hw.memsize`: a number of bytes and a line break.
#[cfg_attr(not(any(test, target_os = "macos")), allow(dead_code))]
fn parse_sysctl_bytes(text: &str) -> Option<u64> {
    text.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_total_of_a_meminfo_text() {
        let text = "MemTotal:       16318416 kB\nMemFree:         1234567 kB\n";

        assert_eq!(parse_meminfo_total_bytes(text), Some(16_318_416 * 1024));
    }

    #[test]
    fn refuses_a_meminfo_text_without_a_total_or_with_another_unit() {
        for text in [
            "",
            "MemFree: 1 kB\n",
            "MemTotal: lots kB\n",
            "MemTotal: 5 MB\n",
            "MemTotal: -5 kB\n",
        ] {
            assert_eq!(parse_meminfo_total_bytes(text), None, "{text:?}");
        }
    }

    #[test]
    fn reads_the_bytes_of_a_sysctl_answer() {
        assert_eq!(parse_sysctl_bytes("17179869184\n"), Some(17_179_869_184));
        assert_eq!(parse_sysctl_bytes("sixteen"), None);
        assert_eq!(parse_sysctl_bytes(""), None);
    }

    #[test]
    fn rounds_down_to_megabytes_and_refuses_nonsense() {
        assert_eq!(megabytes(17_179_869_184), Some(16_384));
        assert_eq!(megabytes(1_572_863), Some(1));
        assert_eq!(megabytes(0), None);
        assert_eq!(megabytes(u64::MAX), None);
    }

    #[test]
    fn this_computer_has_a_plausible_amount_of_memory() {
        // Every supported system answers; a failed reading would only mean a fixed limit.
        let total = OsSystemMemory::new().total_mb();

        assert!(total.is_some_and(|megabytes| megabytes >= 256), "{total:?}");
    }
}
