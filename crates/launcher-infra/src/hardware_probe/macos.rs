//! macOS: `sysctl` and `system_profiler`. Compiles on macOS, **not run on a real machine yet**:
//! the parsers are tested against saved outputs (`parse.rs`).
//!
//! `system_profiler SPDisplaysDataType` gives the graphics chip and the display resolution in one
//! answer. The disk is not read: every Mac sold for years has a solid-state disk, but the few that
//! do not would be reported wrongly, so it is left unknown.

use std::path::Path;

use launcher_domain::hardware::HardwareProfile;

use super::parse::{profiler_adapters, profiler_screen};
use super::{logical_cores, run_text};

const SYSCTL: &str = "/usr/sbin/sysctl";
const SYSTEM_PROFILER: &str = "/usr/sbin/system_profiler";

pub(super) fn read() -> HardwareProfile {
    let displays = run_text(Path::new(SYSTEM_PROFILER), &["SPDisplaysDataType"]);
    HardwareProfile {
        cpu_name: run_text(Path::new(SYSCTL), &["-n", "machdep.cpu.brand_string"])
            .map(|text| text.trim().to_owned()),
        cpu_threads: logical_cores(),
        gpu_names: displays
            .as_deref()
            .map(profiler_adapters)
            .unwrap_or_default(),
        screen: displays.as_deref().and_then(profiler_screen),
        ..HardwareProfile::default()
    }
}
