//! The JVM arguments tuning adds, merged with the ones the player already has.
//!
//! The player's arguments are never removed or changed. A recommended argument is added only when
//! it would not fight one that is there: the same flag, in any form, is left as the player set
//! it, and when the player chose another garbage collector nothing is added (the JVM refuses to
//! start with two).

use crate::launch::JvmArguments;

/// The arguments recommended for every class of computer: the G1 collector with shorter pauses.
/// All of them exist from Java 8 on, so they work with every version of the game.
pub const RECOMMENDED_JVM_FLAGS: [&str; 3] = [
    "-XX:+UseG1GC",
    "-XX:+ParallelRefProcEnabled",
    "-XX:MaxGCPauseMillis=200",
];

/// The flags that choose a garbage collector.
const COLLECTOR_FLAGS: [&str; 5] = [
    "UseSerialGC",
    "UseParallelGC",
    "UseConcMarkSweepGC",
    "UseZGC",
    "UseShenandoahGC",
];

/// `current` plus the recommended arguments it does not have yet, in that order.
#[must_use]
pub fn with_recommended_flags(current: &JvmArguments) -> Vec<String> {
    let mut merged = current.as_slice().to_vec();
    if chooses_another_collector(&merged) {
        return merged;
    }
    for flag in RECOMMENDED_JVM_FLAGS {
        if merged.len() == JvmArguments::MAX_COUNT {
            break;
        }
        if !merged.iter().any(|argument| same_flag(argument, flag)) {
            merged.push(flag.to_owned());
        }
    }
    merged
}

/// The name of an `-XX:` flag without its `+`, `-` or `=value`, or `None` for any other argument.
fn flag_name(argument: &str) -> Option<&str> {
    let flag = argument.strip_prefix("-XX:")?;
    let flag = flag.strip_prefix(['+', '-']).unwrap_or(flag);
    flag.split('=').next()
}

fn same_flag(argument: &str, other: &str) -> bool {
    flag_name(argument).is_some_and(|name| flag_name(other) == Some(name))
}

fn chooses_another_collector(arguments: &[String]) -> bool {
    arguments.iter().any(|argument| {
        argument.starts_with("-XX:+")
            && flag_name(argument).is_some_and(|name| COLLECTOR_FLAGS.contains(&name))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn merged(arguments: &[&str]) -> Vec<String> {
        with_recommended_flags(&JvmArguments::parse(arguments).unwrap())
    }

    #[test]
    fn adds_every_recommended_flag_to_an_empty_list() {
        assert_eq!(merged(&[]), RECOMMENDED_JVM_FLAGS);
    }

    #[test]
    fn keeps_the_arguments_of_the_player_first_and_untouched() {
        let result = merged(&["-Dname=a b", "-XX:+UseG1GC"]);

        assert_eq!(result[..2], ["-Dname=a b", "-XX:+UseG1GC"]);
        assert_eq!(result.len(), 4);
    }

    #[test]
    fn leaves_a_flag_the_player_set_in_another_form() {
        let result = merged(&["-XX:MaxGCPauseMillis=50", "-XX:-ParallelRefProcEnabled"]);

        assert_eq!(
            result,
            [
                "-XX:MaxGCPauseMillis=50",
                "-XX:-ParallelRefProcEnabled",
                "-XX:+UseG1GC"
            ]
        );
    }

    #[test]
    fn adds_nothing_when_the_player_chose_another_collector() {
        for collector in ["-XX:+UseZGC", "-XX:+UseSerialGC", "-XX:+UseShenandoahGC"] {
            assert_eq!(merged(&[collector]), [collector], "{collector}");
        }
        // Switching a collector off is not choosing it.
        assert!(merged(&["-XX:-UseZGC"]).contains(&"-XX:+UseG1GC".to_owned()));
    }

    #[test]
    fn never_goes_over_the_limit_of_arguments() {
        let full: Vec<String> = (0..JvmArguments::MAX_COUNT)
            .map(|index| format!("-Dkey{index}=1"))
            .collect();
        let current = JvmArguments::parse(&full).unwrap();

        assert_eq!(with_recommended_flags(&current), full);
    }

    #[test]
    fn the_merged_list_is_always_valid() {
        assert!(JvmArguments::parse(merged(&[])).is_ok());
    }
}
