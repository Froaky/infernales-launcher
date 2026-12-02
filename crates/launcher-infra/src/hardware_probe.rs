//! Reads the computer: processor, graphics adapters, disk and screen. Local and read-only.
//!
//! It makes **no network request** and writes nothing; it runs only when a use case asks (the
//! answer is kept for the rest of the run, since the parts of a computer do not change while the
//! launcher is open) and never at startup. No dependency was added for it: the processor cores
//! come from the standard library, the memory from [`SystemMemory`](launcher_app::ports::SystemMemory)
//! and the rest from the operating system, read as text:
//!
//! | System | Processor | Graphics adapters | Disk | Screen |
//! |---|---|---|---|---|
//! | Windows | `reg.exe query` of the processor key | `reg.exe query` of the display class key | not read | not read |
//! | Linux (untested) | `/proc/cpuinfo` | `lspci -mm` | `/sys/block/*/queue/rotational` | not read |
//! | macOS (untested) | `sysctl machdep.cpu.brand_string` | `system_profiler SPDisplaysDataType` | not read | the same `system_profiler` text |
//!
//! Every program is run by its absolute path with its arguments as a list, never through a shell
//! (`AGENTS.md` section 10). The reasoning, with the PowerShell and library alternatives that
//! were measured, is in `docs/decisiones/0022-lectura-del-hardware.md`.
//!
//! The Linux and macOS readers compile on their systems but have not been run on real machines
//! yet: only their text parsers are tested, against saved outputs.

mod parse;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

use launcher_app::ports::HardwareProbe;
use launcher_domain::hardware::{HardwareProfile, MAX_CPU_THREADS, MAX_GPU_NAMES, MAX_NAME_LENGTH};

/// `CREATE_NO_WINDOW` from the Windows API: the process gets no console window.
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// [`HardwareProbe`] over the real computer.
#[derive(Debug, Default)]
pub struct OsHardwareProbe {
    profile: OnceLock<HardwareProfile>,
}

impl OsHardwareProbe {
    /// A probe that has not read the computer yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl HardwareProbe for OsHardwareProbe {
    fn probe(&self) -> HardwareProfile {
        self.profile
            .get_or_init(|| finish(&read_platform()))
            .clone()
    }
}

#[cfg(windows)]
fn read_platform() -> HardwareProfile {
    windows::read()
}

#[cfg(target_os = "linux")]
fn read_platform() -> HardwareProfile {
    linux::read()
}

#[cfg(target_os = "macos")]
fn read_platform() -> HardwareProfile {
    macos::read()
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn read_platform() -> HardwareProfile {
    HardwareProfile::default()
}

/// The logical cores of the processor, as the standard library counts them.
fn logical_cores() -> Option<u16> {
    std::thread::available_parallelism()
        .ok()
        .map(|count| u16::try_from(count.get()).unwrap_or(u16::MAX))
}

/// The standard output of `program` run with `arguments`, or `None` when it cannot be run or
/// fails. The program is an absolute path, never looked up in `PATH`, and no shell is involved.
fn run_text(program: &Path, arguments: &[&str]) -> Option<String> {
    let mut command = Command::new(program);
    command
        .args(arguments)
        .stdin(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command.output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// What a probe reports: the readings made safe to keep. Names are trimmed and cut to the
/// longest accepted, adapters are listed once and no more than the profile keeps, and a number
/// that makes no sense is dropped, so the profile passes the same checks as one the player
/// types. The memory is never set: it comes from another port.
fn finish(reading: &HardwareProfile) -> HardwareProfile {
    let cpu_name = reading.cpu_name.as_deref().and_then(tidy_name);
    let mut gpu_names: Vec<String> = Vec::new();
    for name in reading.gpu_names.iter().filter_map(|name| tidy_name(name)) {
        if !gpu_names
            .iter()
            .any(|known| known.eq_ignore_ascii_case(&name))
        {
            gpu_names.push(name);
        }
    }
    gpu_names.truncate(MAX_GPU_NAMES);
    let profile = HardwareProfile {
        cpu_name,
        cpu_threads: reading
            .cpu_threads
            .filter(|count| (1..=MAX_CPU_THREADS).contains(count)),
        memory_mb: None,
        gpu_names,
        disk: reading.disk,
        screen: reading.screen,
    };
    // Whatever slipped through (a screen of zero pixels, say) is not worth keeping.
    profile.clone().checked().unwrap_or(HardwareProfile {
        screen: None,
        ..profile
    })
}

/// The name without surrounding spaces, control characters or excess length; `None` if empty.
fn tidy_name(name: &str) -> Option<String> {
    let clean: String = name
        .chars()
        .filter(|character| !character.is_control())
        .take(MAX_NAME_LENGTH + 1)
        .collect();
    let clean = clean.trim();
    let clean: String = clean.chars().take(MAX_NAME_LENGTH).collect();
    let clean = clean.trim_end();
    (!clean.is_empty()).then(|| clean.to_owned())
}

#[cfg(test)]
#[path = "hardware_probe_tests.rs"]
mod tests;
