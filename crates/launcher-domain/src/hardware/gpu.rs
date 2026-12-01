//! The table of graphics adapter families and the performance class of each.
//!
//! The table is public data on purpose: anyone can read why a card is rated the way it is, and
//! adding a family is adding a row. Names are matched without case. A row matches when its
//! marker appears as a word and, for rows with a `models` range, the number that follows the
//! marker is inside it (`RTX 4070 Ti` has the model number 4070). The first row that matches
//! wins, so the specific rows go before the general ones.
//!
//! The classes are rough on purpose: they say how much load a card carries for Minecraft, not
//! how fast it is. A name that is in no row has no class, and the rules treat it as integrated.

/// How much load a graphics adapter carries for the game.
///
/// The order is the order of strength: `Integrated < Basic < Mid < High`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GpuClass {
    /// Integrated, virtual or software graphics.
    Integrated,
    /// An old or entry-level dedicated card.
    Basic,
    /// A mainstream dedicated card.
    Mid,
    /// A high-end dedicated card.
    High,
}

/// One row of the table: a family of adapters and its class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GpuFamily {
    /// Lowercase text that identifies the family inside an adapter name.
    pub marker: &'static str,
    /// When set, the first and last model number (inclusive) the row covers. The number is the
    /// one that follows the marker in the name.
    pub models: Option<(u32, u32)>,
    /// The class of the family.
    pub class: GpuClass,
}

const fn family(marker: &'static str, class: GpuClass) -> GpuFamily {
    GpuFamily {
        marker,
        models: None,
        class,
    }
}

const fn models(marker: &'static str, from: u32, to: u32, class: GpuClass) -> GpuFamily {
    GpuFamily {
        marker,
        models: Some((from, to)),
        class,
    }
}

use GpuClass::{Basic, High, Integrated, Mid};

/// Every family the rules know, in matching order (first match wins).
pub const GPU_FAMILIES: &[GpuFamily] = &[
    // Virtual and software adapters: they do not render with a real card.
    family("microsoft basic", Integrated),
    family("llvmpipe", Integrated),
    family("swiftshader", Integrated),
    family("virtualbox", Integrated),
    family("vmware", Integrated),
    family("virtio", Integrated),
    family("parallels", Integrated),
    // Intel integrated graphics, and Arc: the Arc that is part of a processor is integrated.
    family("uhd graphics", Integrated),
    family("hd graphics", Integrated),
    family("iris", Integrated),
    family("xe graphics", Integrated),
    family("intel(r) graphics", Integrated),
    family("intel graphics", Integrated),
    family("arc(tm) graphics", Integrated),
    family("arc graphics", Integrated),
    family("arc(tm) a3", Basic),
    family("arc a3", Basic),
    family("arc(tm) a", Mid),
    family("arc a", Mid),
    family("arc(tm) b", Mid),
    family("arc b", Mid),
    // NVIDIA, newest first. The tens of the model number tell the tier inside a generation.
    models("rtx", 5070, 5099, High),
    models("rtx", 5000, 5069, Mid),
    models("rtx", 4070, 4099, High),
    models("rtx", 4000, 4069, Mid),
    models("rtx", 3070, 3099, High),
    models("rtx", 3000, 3069, Mid),
    models("rtx", 2070, 2099, High),
    models("rtx", 2000, 2069, Mid),
    family("titan", High),
    models("gtx", 1600, 1699, Mid),
    models("gtx", 1070, 1099, High),
    models("gtx", 1060, 1069, Mid),
    models("gtx", 1000, 1059, Basic),
    models("gtx", 970, 999, Mid),
    models("gtx", 100, 969, Basic),
    models("gt", 1, 9999, Basic),
    family("geforce mx", Basic),
    // AMD discrete cards.
    family("rx vega 56", High),
    family("rx vega 64", High),
    family("radeon vii", High),
    models("rx", 9070, 9099, High),
    models("rx", 9000, 9069, Mid),
    models("rx", 7700, 7999, High),
    models("rx", 7600, 7699, Mid),
    models("rx", 7000, 7599, Basic),
    models("rx", 6700, 6999, High),
    models("rx", 6600, 6699, Mid),
    models("rx", 6000, 6599, Basic),
    models("rx", 5700, 5999, High),
    models("rx", 5000, 5699, Mid),
    models("rx", 570, 599, Mid),
    models("rx", 500, 569, Basic),
    models("rx", 470, 499, Mid),
    models("rx", 400, 469, Basic),
    // AMD integrated graphics (including the Vega of old Ryzen processors).
    family("radeon(tm) graphics", Integrated),
    family("radeon graphics", Integrated),
    family("vega", Integrated),
    // Apple silicon: judged as mainstream, the Pro, Max and Ultra chips are not told apart.
    family("apple", Mid),
];

/// The class of the adapter called `name`, or `None` when no row of [`GPU_FAMILIES`] matches.
///
/// # Examples
///
/// ```
/// use launcher_domain::hardware::{GpuClass, classify_gpu};
///
/// assert_eq!(classify_gpu("NVIDIA GeForce RTX 4070 Ti"), Some(GpuClass::High));
/// assert_eq!(classify_gpu("Intel(R) UHD Graphics 620"), Some(GpuClass::Integrated));
/// assert_eq!(classify_gpu("Mystery Graphics 9000"), None);
/// ```
#[must_use]
pub fn classify_gpu(name: &str) -> Option<GpuClass> {
    let name = name.to_lowercase();
    GPU_FAMILIES
        .iter()
        .find(|row| matches_row(row, &name))
        .map(|row| row.class)
}

fn matches_row(row: &GpuFamily, name: &str) -> bool {
    let mut from = 0;
    while let Some(offset) = name[from..].find(row.marker) {
        let start = from + offset;
        let end = start + row.marker.len();
        if is_word_start(name, start) && ends_the_word(row.marker, name, end) {
            match row.models {
                None => return true,
                Some((first, last)) => {
                    if model_after(name, end).is_some_and(|model| (first..=last).contains(&model)) {
                        return true;
                    }
                }
            }
        }
        from = end;
    }
    false
}

/// The marker does not start in the middle of a word (`gt` is not the end of `gigabyte`).
fn is_word_start(name: &str, start: usize) -> bool {
    name[..start]
        .chars()
        .next_back()
        .is_none_or(|before| !before.is_alphanumeric())
}

/// A marker that ends with a letter or digit is not followed by a letter, so `gt` does not match
/// `gtx` and `arc` does not match `archer`. A marker ending in a symbol or a space needs nothing.
fn ends_the_word(marker: &str, name: &str, end: usize) -> bool {
    let ends_with_text = marker
        .chars()
        .next_back()
        .is_some_and(char::is_alphanumeric);
    !ends_with_text
        || name[end..]
            .chars()
            .next()
            .is_none_or(|after| !after.is_alphabetic())
}

/// The number that follows `end`, after spaces: `4070` in `rtx 4070 ti`.
fn model_after(name: &str, end: usize) -> Option<u32> {
    let digits: String = name[end..]
        .trim_start()
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn class(name: &str) -> Option<GpuClass> {
        classify_gpu(name)
    }

    #[test]
    fn classes_are_ordered_from_integrated_to_high() {
        assert!(GpuClass::Integrated < GpuClass::Basic);
        assert!(GpuClass::Basic < GpuClass::Mid);
        assert!(GpuClass::Mid < GpuClass::High);
    }

    #[test]
    fn rates_the_nvidia_families() {
        assert_eq!(class("NVIDIA GeForce RTX 4090"), Some(High));
        assert_eq!(class("NVIDIA GeForce RTX 4070 Ti SUPER"), Some(High));
        assert_eq!(class("NVIDIA GeForce RTX 3060 Laptop GPU"), Some(Mid));
        assert_eq!(class("NVIDIA GeForce RTX 2060"), Some(Mid));
        assert_eq!(class("NVIDIA GeForce GTX 1660 Ti"), Some(Mid));
        assert_eq!(class("NVIDIA GeForce GTX 1080"), Some(High));
        assert_eq!(class("NVIDIA GeForce GTX 1060 6GB"), Some(Mid));
        assert_eq!(class("NVIDIA GeForce GTX 1050 Ti"), Some(Basic));
        assert_eq!(class("NVIDIA GeForce GTX 750 Ti"), Some(Basic));
        assert_eq!(class("NVIDIA GeForce GT 710"), Some(Basic));
        assert_eq!(class("NVIDIA GeForce MX450"), Some(Basic));
    }

    #[test]
    fn rates_the_amd_families() {
        assert_eq!(class("AMD Radeon RX 7900 XTX"), Some(High));
        assert_eq!(class("AMD Radeon RX 6600 XT"), Some(Mid));
        assert_eq!(class("AMD Radeon RX 6500 XT"), Some(Basic));
        assert_eq!(class("AMD Radeon RX 580 Series"), Some(Mid));
        assert_eq!(class("AMD Radeon RX 560"), Some(Basic));
        assert_eq!(class("Radeon RX Vega 64"), Some(High));
    }

    #[test]
    fn the_vega_of_a_ryzen_processor_is_integrated_not_a_card() {
        assert_eq!(
            class("AMD Radeon(TM) RX Vega 11 Graphics"),
            Some(Integrated)
        );
        assert_eq!(class("AMD Radeon(TM) Graphics"), Some(Integrated));
        assert_eq!(class("AMD Radeon Vega 8 Graphics"), Some(Integrated));
    }

    #[test]
    fn rates_intel_and_the_rest() {
        assert_eq!(class("Intel(R) UHD Graphics 620"), Some(Integrated));
        assert_eq!(class("Intel(R) Iris(R) Xe Graphics"), Some(Integrated));
        assert_eq!(class("Intel(R) Arc(TM) Graphics"), Some(Integrated));
        assert_eq!(class("Intel(R) Arc(TM) A750 Graphics"), Some(Mid));
        assert_eq!(class("Intel(R) Arc(TM) A380 Graphics"), Some(Basic));
        assert_eq!(class("Apple M2"), Some(Mid));
        assert_eq!(class("Microsoft Basic Display Adapter"), Some(Integrated));
        assert_eq!(class("llvmpipe (LLVM 15.0.7, 256 bits)"), Some(Integrated));
    }

    #[test]
    fn a_marker_inside_another_word_does_not_match() {
        assert_eq!(class("Gigatron Graphics 1000"), None);
        assert_eq!(class("Archer Graphics"), None);
        assert_eq!(class("NVIDIA GeForce GTX Titan"), Some(High));
    }

    #[test]
    fn an_unknown_name_has_no_class() {
        assert_eq!(class(""), None);
        assert_eq!(class("Mystery Graphics 9000"), None);
        assert_eq!(class("NVIDIA RTX A2000"), None);
    }

    #[test]
    fn the_rows_that_cover_a_marker_do_not_overlap() {
        // First match wins, but two rows for the same model would hide one another.
        for (index, row) in GPU_FAMILIES.iter().enumerate() {
            let Some((first, last)) = row.models else {
                continue;
            };
            assert!(first <= last, "{}", row.marker);
            for other in &GPU_FAMILIES[index + 1..] {
                let overlaps = other.marker == row.marker
                    && other
                        .models
                        .is_some_and(|(from, to)| from <= last && first <= to);
                assert!(!overlaps, "{} {first}-{last} overlaps", row.marker);
            }
        }
    }
}
