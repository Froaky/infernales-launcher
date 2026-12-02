//! Windows: the processor and the graphics adapters from the registry, through `reg.exe`.
//!
//! `reg.exe` is part of every Windows and answers in about 40 ms, against about 400 ms to start
//! PowerShell for the same question (measured in `docs/decisiones/0022-lectura-del-hardware.md`).
//! Both keys are the ones the system itself fills in: the processor key and the display adapter
//! class (`{4d36e968-e325-11ce-bfc1-08002be10318}`). The disk and the screen are not read: there
//! is no cheap way without a library that needs `unsafe`.

use std::ffi::OsString;
use std::path::PathBuf;

use launcher_domain::hardware::HardwareProfile;

use super::parse::{is_virtual_adapter, registry_values};
use super::{logical_cores, run_text};

const PROCESSOR_KEY: &str = r"HKLM\HARDWARE\DESCRIPTION\System\CentralProcessor\0";
const PROCESSOR_VALUE: &str = "ProcessorNameString";
const DISPLAY_CLASS_KEY: &str =
    r"HKLM\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
const ADAPTER_VALUE: &str = "DriverDesc";

pub(super) fn read() -> HardwareProfile {
    let registry = registry_tool(std::env::var_os("SystemRoot"));
    let query = |key: &str, value: &str, recursive: bool| {
        let program = registry.as_deref()?;
        let mut arguments = vec!["query", key];
        if recursive {
            arguments.push("/s");
        }
        arguments.extend(["/v", value]);
        run_text(program, &arguments)
    };
    HardwareProfile {
        cpu_name: query(PROCESSOR_KEY, PROCESSOR_VALUE, false)
            .and_then(|text| registry_values(&text, PROCESSOR_VALUE).into_iter().next()),
        cpu_threads: logical_cores(),
        gpu_names: query(DISPLAY_CLASS_KEY, ADAPTER_VALUE, true)
            .map(|text| registry_values(&text, ADAPTER_VALUE))
            .unwrap_or_default()
            .into_iter()
            .filter(|name| !is_virtual_adapter(name))
            .collect(),
        ..HardwareProfile::default()
    }
}

/// `reg.exe` in the system folder, or `None` when the folder is not known or not absolute.
/// Never looked up in `PATH`, so a program of the same name elsewhere is not run.
fn registry_tool(system_root: Option<OsString>) -> Option<PathBuf> {
    let program = PathBuf::from(system_root?).join("System32").join("reg.exe");
    program.is_absolute().then_some(program)
}

#[cfg(test)]
mod tests {
    use launcher_app::ports::HardwareProbe;
    use launcher_app::testing::tuning_contract::check_hardware_probe_contract;

    use super::*;
    use crate::hardware_probe::OsHardwareProbe;

    #[test]
    fn finds_the_registry_tool_only_by_an_absolute_system_folder() {
        assert_eq!(
            registry_tool(Some(OsString::from(r"C:\Windows"))),
            Some(PathBuf::from(r"C:\Windows\System32\reg.exe"))
        );
        assert_eq!(registry_tool(Some(OsString::from("Windows"))), None);
        assert_eq!(registry_tool(None), None);
    }

    #[test]
    fn this_windows_computer_honours_the_probe_contract_and_has_cores_and_a_processor_name() {
        let probe = OsHardwareProbe::new();

        check_hardware_probe_contract(&probe);

        let profile = probe.probe();
        assert!(profile.cpu_threads.is_some_and(|threads| threads > 0));
        assert!(profile.cpu_name.is_some(), "{profile:?}");
    }
}
