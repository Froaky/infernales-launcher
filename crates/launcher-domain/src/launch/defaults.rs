//! JVM arguments for versions whose files do not set the classpath themselves.
//!
//! Versions in the old format (`minecraftArguments`, up to 1.12.2) publish no JVM arguments:
//! the launcher supplies them. These are the ones the official launcher uses, the same that
//! the modern files publish. The Windows 10 property pair (`-Dos.name=Windows 10`) is left out
//! because the system version is not known (`docs/ARQUITECTURA.md`, section 11).

use std::collections::BTreeMap;

use crate::version::arguments::Argument;
use crate::version::rules::{Arch, OsCondition, OsName, Rule, RuleAction};

/// Placeholder whose presence shows that a version sets its own classpath.
pub(crate) const CLASSPATH_PLACEHOLDER: &str = "${classpath}";

const HEAP_DUMP_PATH: &str =
    "-XX:HeapDumpPath=MojangTricksIntelDriversForPerformance_javaw.exe_minecraft.exe.heapdump";

/// The default JVM arguments, with the same conditions as in the modern files.
pub(crate) fn default_jvm_arguments() -> Vec<Argument> {
    vec![
        only_on(os(OsName::MacOs), &["-XstartOnFirstThread"]),
        only_on(os(OsName::Windows), &[HEAP_DUMP_PATH]),
        only_on(arch(Arch::X86), &["-Xss1M"]),
        plain("-Djava.library.path=${natives_directory}"),
        plain("-Dminecraft.launcher.brand=${launcher_name}"),
        plain("-Dminecraft.launcher.version=${launcher_version}"),
        plain("-cp"),
        plain(CLASSPATH_PLACEHOLDER),
    ]
}

fn plain(value: &str) -> Argument {
    Argument::Plain(value.to_owned())
}

fn only_on(condition: OsCondition, values: &[&str]) -> Argument {
    Argument::Conditional {
        rules: vec![Rule {
            action: RuleAction::Allow,
            os: Some(condition),
            features: BTreeMap::new(),
        }],
        values: values.iter().map(|value| (*value).to_owned()).collect(),
    }
}

fn os(name: OsName) -> OsCondition {
    OsCondition {
        name: Some(name),
        ..OsCondition::default()
    }
}

fn arch(arch: Arch) -> OsCondition {
    OsCondition {
        arch: Some(arch),
        ..OsCondition::default()
    }
}
