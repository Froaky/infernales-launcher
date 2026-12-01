//! Parsers of the text the operating systems answer. Pure, so they are tested on every system
//! against saved outputs, even the ones whose reader only runs on another system.

// Each system uses its own parsers; the others are only compiled for the tests.
#![cfg_attr(not(test), allow(dead_code))]

use launcher_domain::hardware::{DiskKind, Screen};

/// The marker of a text value in the output of `reg.exe query`.
const REGISTRY_TEXT_TYPE: &str = "REG_SZ";
/// Names of adapters that are not a graphics card: remote and virtual displays that drivers
/// such as game streaming or remote desktop add. Matched without case.
const VIRTUAL_ADAPTERS: [&str; 6] = [
    "virtual display",
    "virtual monitor",
    "remote display",
    "indirect display",
    "displaylink",
    "citrix",
];

/// The values called `name` in the output of `reg.exe query ... /s /v <name>`, in order.
///
/// A line reads `    DriverDesc    REG_SZ    Intel(R) Iris(R) Xe Graphics`. The header and the
/// summary lines are in the language of the system and are skipped.
pub(super) fn registry_values(text: &str, name: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let rest = line.trim_start().strip_prefix(name)?;
            let value = rest.trim_start().strip_prefix(REGISTRY_TEXT_TYPE)?;
            let value = value.trim();
            (rest.starts_with(char::is_whitespace) && !value.is_empty()).then(|| value.to_owned())
        })
        .collect()
}

/// Whether `name` is a virtual or remote display adapter rather than a graphics card.
pub(super) fn is_virtual_adapter(name: &str) -> bool {
    let name = name.to_lowercase();
    VIRTUAL_ADAPTERS.iter().any(|marker| name.contains(marker))
}

/// The first `model name` of a `/proc/cpuinfo` text.
pub(super) fn cpuinfo_model_name(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        let value = value.trim();
        (key.trim() == "model name" && !value.is_empty()).then(|| value.to_owned())
    })
}

/// The graphics adapters of `lspci -mm`, as "vendor device". A line reads
/// `01:00.0 "3D controller" "NVIDIA Corporation" "GA106M [GeForce RTX 3060 Mobile]" -ra1 ...`.
pub(super) fn lspci_adapters(text: &str) -> Vec<String> {
    const DISPLAY_CLASSES: [&str; 3] = ["VGA compatible", "3D controller", "Display controller"];
    text.lines()
        .filter_map(|line| {
            let fields = quoted_fields(line);
            let [class, vendor, device, ..] = fields.as_slice() else {
                return None;
            };
            DISPLAY_CLASSES
                .iter()
                .any(|display| class.contains(display))
                .then(|| format!("{vendor} {device}"))
        })
        .collect()
}

/// The texts between double quotes of `line`.
fn quoted_fields(line: &str) -> Vec<String> {
    line.split('"')
        .enumerate()
        .filter(|(index, _)| index % 2 == 1)
        .map(|(_, field)| field.to_owned())
        .collect()
}

/// The kind of disk given whether each block device spins: a computer with any solid-state disk
/// is judged by it (the system and the games are normally there), one with only spinning disks
/// is a hard-disk computer, and one with no readable disk is unknown.
pub(super) fn disk_kind(is_rotational: &[bool]) -> Option<DiskKind> {
    if is_rotational.iter().any(|rotates| !rotates) {
        Some(DiskKind::Ssd)
    } else if is_rotational.is_empty() {
        None
    } else {
        Some(DiskKind::Hdd)
    }
}

/// The `Chipset Model` lines of `system_profiler SPDisplaysDataType`.
pub(super) fn profiler_adapters(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let value = line.trim().strip_prefix("Chipset Model:")?.trim();
            (!value.is_empty()).then(|| value.to_owned())
        })
        .collect()
}

/// The first `Resolution` line of `system_profiler SPDisplaysDataType`, which is the main
/// display: `Resolution: 3024 x 1964 Retina`.
pub(super) fn profiler_screen(text: &str) -> Option<Screen> {
    let value = text
        .lines()
        .find_map(|line| line.trim().strip_prefix("Resolution:"))?;
    let mut numbers = value
        .split(|character: char| !character.is_ascii_digit())
        .filter(|piece| !piece.is_empty())
        .map(str::parse::<u32>);
    let width = numbers.next()?.ok()?;
    let height = numbers.next()?.ok()?;
    Some(Screen { width, height })
}

#[cfg(test)]
mod tests {
    use super::*;

    const REGISTRY_ADAPTERS: &str =
        include_str!("../../tests/fixtures/hardware/reg-display-adapters.txt");
    const REGISTRY_PROCESSOR: &str =
        include_str!("../../tests/fixtures/hardware/reg-processor.txt");
    const LSPCI: &str = include_str!("../../tests/fixtures/hardware/lspci-mm.txt");
    const CPUINFO: &str = include_str!("../../tests/fixtures/hardware/cpuinfo-x86.txt");
    const PROFILER: &str =
        include_str!("../../tests/fixtures/hardware/system-profiler-displays-m2.txt");

    #[test]
    fn reads_every_adapter_the_registry_lists() {
        assert_eq!(
            registry_values(REGISTRY_ADAPTERS, "DriverDesc"),
            [
                "Intel(R) Iris(R) Xe Graphics",
                "NVIDIA GeForce RTX 3060 Laptop GPU",
                "Parsec Virtual Display Adapter",
                "NVIDIA GeForce RTX 3060 Laptop GPU"
            ]
        );
    }

    #[test]
    fn reads_the_processor_name_from_the_registry() {
        assert_eq!(
            registry_values(REGISTRY_PROCESSOR, "ProcessorNameString"),
            ["13th Gen Intel(R) Core(TM) i7-1355U"]
        );
    }

    #[test]
    fn ignores_registry_lines_that_are_not_text_values_of_that_name() {
        let text = "    DriverDescription    REG_SZ    other\n    DriverDesc    REG_DWORD    0x1\n    DriverDesc    REG_SZ    \n";

        assert_eq!(registry_values(text, "DriverDesc"), Vec::<String>::new());
        assert_eq!(registry_values("", "DriverDesc"), Vec::<String>::new());
    }

    #[test]
    fn tells_virtual_adapters_from_cards() {
        assert!(is_virtual_adapter("Parsec Virtual Display Adapter"));
        assert!(is_virtual_adapter("Microsoft Remote Display Adapter"));
        assert!(!is_virtual_adapter("NVIDIA GeForce RTX 3060"));
        assert!(!is_virtual_adapter("Microsoft Basic Display Adapter"));
    }

    #[test]
    fn reads_the_model_name_of_the_first_processor() {
        assert_eq!(
            cpuinfo_model_name(CPUINFO).as_deref(),
            Some("12th Gen Intel(R) Core(TM) i7-1260P")
        );
        assert_eq!(cpuinfo_model_name("processor\t: 0\n"), None);
    }

    #[test]
    fn reads_only_the_display_devices_of_lspci() {
        assert_eq!(
            lspci_adapters(LSPCI),
            [
                "Intel Corporation Alder Lake-P GT2 [Iris Xe Graphics]",
                "NVIDIA Corporation GA106M [GeForce RTX 3060 Mobile / Max-Q]",
                "Advanced Micro Devices, Inc. [AMD/ATI] Navi 23 [Radeon RX 6600/6600 XT/6600M]"
            ]
        );
        assert_eq!(
            lspci_adapters("garbage\n\n\"VGA compatible controller\"\n"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn the_names_lspci_gives_are_classified() {
        use launcher_domain::hardware::{GpuClass, classify_gpu};

        let classes: Vec<_> = lspci_adapters(LSPCI)
            .iter()
            .map(|name| classify_gpu(name))
            .collect();

        assert_eq!(
            classes,
            [
                Some(GpuClass::Integrated),
                Some(GpuClass::Mid),
                Some(GpuClass::Mid)
            ]
        );
    }

    #[test]
    fn judges_the_disk_by_the_best_one() {
        assert_eq!(disk_kind(&[true, false]), Some(DiskKind::Ssd));
        assert_eq!(disk_kind(&[false]), Some(DiskKind::Ssd));
        assert_eq!(disk_kind(&[true, true]), Some(DiskKind::Hdd));
        assert_eq!(disk_kind(&[]), None);
    }

    #[test]
    fn reads_the_chip_and_the_main_display_from_the_system_profiler() {
        assert_eq!(profiler_adapters(PROFILER), ["Apple M2"]);
        assert_eq!(
            profiler_screen(PROFILER),
            Some(Screen {
                width: 3024,
                height: 1964
            })
        );
        assert_eq!(profiler_screen("Resolution: wide\n"), None);
        assert_eq!(profiler_adapters(""), Vec::<String>::new());
    }
}
