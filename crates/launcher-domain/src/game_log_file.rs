//! Log files of the game: how they are named and which ones to throw away.
//!
//! Each play of an instance writes `instances/<id>/logs/infernales-<date>.log`, where the date
//! is when the play started, in UTC (the domain knows no time zone), as
//! `YYYY-MM-DD_HH-MM-SS`. Names sort by date, so keeping the newest files is a matter of
//! sorting names. Only names written here are ever matched, so rotation never removes a file
//! the player put in the folder.

use crate::instance::Timestamp;

/// Prefix of every log file name.
const PREFIX: &str = "infernales-";
/// Extension of every log file name.
const SUFFIX: &str = ".log";
/// How many log files an instance keeps: the newest ones.
pub const KEPT_LOG_FILES: usize = 10;

const SECONDS_PER_DAY: i64 = 86_400;
/// Length of `YYYY-MM-DD_HH-MM-SS`.
const DATE_LENGTH: usize = 19;

/// The name of the log file of a play that started at `started`. `repeat` is 0 for the first
/// file of that second; when two plays start in the same second the later ones take 1, 2…
///
/// # Examples
///
/// ```
/// use launcher_domain::game_log_file::log_file_name;
/// use launcher_domain::instance::Timestamp;
///
/// let started = Timestamp::from_unix_seconds(1_764_600_000);
/// assert_eq!(log_file_name(started, 0), "infernales-2025-12-01_14-40-00.log");
/// assert_eq!(log_file_name(started, 2), "infernales-2025-12-01_14-40-00-2.log");
/// ```
#[must_use]
pub fn log_file_name(started: Timestamp, repeat: u32) -> String {
    let (year, month, day, hour, minute, second) = civil(started);
    let date = format!("{year:04}-{month:02}-{day:02}_{hour:02}-{minute:02}-{second:02}");
    if repeat == 0 {
        format!("{PREFIX}{date}{SUFFIX}")
    } else {
        format!("{PREFIX}{date}-{repeat}{SUFFIX}")
    }
}

/// Whether `name` is exactly a name [`log_file_name`] writes.
#[must_use]
pub fn is_log_file_name(name: &str) -> bool {
    let Some(middle) = name
        .strip_prefix(PREFIX)
        .and_then(|rest| rest.strip_suffix(SUFFIX))
    else {
        return false;
    };
    let Some(date) = middle.get(..DATE_LENGTH) else {
        return false;
    };
    let repeat = &middle[DATE_LENGTH..];
    is_date(date)
        && (repeat.is_empty()
            || repeat.strip_prefix('-').is_some_and(|digits| {
                !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
            }))
}

fn is_date(text: &str) -> bool {
    // `YYYY-MM-DD_HH-MM-SS`: digits everywhere except the separators.
    text.bytes()
        .enumerate()
        .all(|(position, byte)| match position {
            4 | 7 | 13 | 16 => byte == b'-',
            10 => byte == b'_',
            _ => byte.is_ascii_digit(),
        })
}

/// The names to delete so that only the `keep` newest log files remain. Names that are not
/// log file names are never returned.
///
/// # Examples
///
/// ```
/// use launcher_domain::game_log_file::files_to_delete;
///
/// let names = [
///     "infernales-2025-12-01_10-00-00.log".to_owned(),
///     "infernales-2025-12-03_10-00-00.log".to_owned(),
///     "infernales-2025-12-02_10-00-00.log".to_owned(),
///     "crash-report.txt".to_owned(),
/// ];
/// assert_eq!(files_to_delete(&names, 2), ["infernales-2025-12-01_10-00-00.log"]);
/// ```
#[must_use]
pub fn files_to_delete(names: &[String], keep: usize) -> Vec<String> {
    let mut logs: Vec<&String> = names.iter().filter(|name| is_log_file_name(name)).collect();
    // Newest first. A repeat (`-2`) sorts after the plain name of its second, as it should
    // be newer; comparing `.log` against `-` would get it backwards, so compare by the stem.
    logs.sort_by(|a, b| sort_key(b).cmp(&sort_key(a)));
    logs.into_iter().skip(keep).cloned().collect()
}

fn sort_key(name: &str) -> (&str, u64) {
    let middle = name
        .strip_prefix(PREFIX)
        .and_then(|rest| rest.strip_suffix(SUFFIX))
        .unwrap_or(name);
    let date = middle.get(..DATE_LENGTH).unwrap_or(middle);
    let repeat = middle
        .get(DATE_LENGTH..)
        .and_then(|rest| rest.strip_prefix('-'))
        .and_then(|digits| digits.parse().ok())
        .unwrap_or(0);
    (date, repeat)
}

/// Year, month, day, hour, minute and second of `moment` in UTC (the civil-from-days
/// algorithm of Howard Hinnant).
fn civil(moment: Timestamp) -> (i64, i64, i64, i64, i64, i64) {
    let seconds = i64::try_from(moment.unix_seconds()).unwrap_or(i64::MAX / 2);
    let days = seconds.div_euclid(SECONDS_PER_DAY);
    let of_day = seconds.rem_euclid(SECONDS_PER_DAY);
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (
        year,
        month,
        day,
        of_day / 3600,
        of_day % 3600 / 60,
        of_day % 60,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(seconds: u64) -> Timestamp {
        Timestamp::from_unix_seconds(seconds)
    }

    #[test]
    fn names_a_file_after_the_start_of_the_play_in_utc() {
        assert_eq!(
            log_file_name(at(0), 0),
            "infernales-1970-01-01_00-00-00.log"
        );
        assert_eq!(
            log_file_name(at(1_764_600_000), 0),
            "infernales-2025-12-01_14-40-00.log"
        );
    }

    #[test]
    fn handles_leap_days_and_the_end_of_a_year() {
        // 2024-02-29 23:59:59 and 2024-12-31 00:00:00.
        assert_eq!(
            log_file_name(at(1_709_251_199), 0),
            "infernales-2024-02-29_23-59-59.log"
        );
        assert_eq!(
            log_file_name(at(1_735_603_200), 0),
            "infernales-2024-12-31_00-00-00.log"
        );
    }

    #[test]
    fn tells_a_repeated_start_apart() {
        assert_eq!(
            log_file_name(at(0), 3),
            "infernales-1970-01-01_00-00-00-3.log"
        );
    }

    #[test]
    fn recognises_only_the_names_it_writes() {
        for name in [
            "infernales-2025-12-01_14-40-00.log",
            "infernales-2025-12-01_14-40-00-2.log",
        ] {
            assert!(is_log_file_name(name), "{name}");
        }
        for name in [
            "",
            "latest.log",
            "infernales-.log",
            "infernales-2025-12-01_14-40-00.txt",
            "infernales-2025-12-01 14-40-00.log",
            "infernales-2025-12-01_14-40-00-.log",
            "infernales-2025-12-01_14-40-00-x.log",
            "infernales-2025-12-01_14-40-00.log.old",
            "xinfernales-2025-12-01_14-40-00.log",
            "infernales-áááááááááááááááááááá.log",
        ] {
            assert!(!is_log_file_name(name), "{name}");
        }
    }

    #[test]
    fn deletes_the_oldest_and_keeps_the_newest() {
        let names: Vec<String> = (1..=12)
            .map(|day| log_file_name(at(86_400 * day), 0))
            .collect();

        let doomed = files_to_delete(&names, KEPT_LOG_FILES);

        assert_eq!(
            doomed,
            [
                "infernales-1970-01-03_00-00-00.log",
                "infernales-1970-01-02_00-00-00.log"
            ]
        );
    }

    #[test]
    fn a_repeat_counts_as_newer_than_the_file_of_its_second() {
        let names = vec![
            log_file_name(at(100), 0),
            log_file_name(at(100), 1),
            log_file_name(at(100), 10),
            log_file_name(at(100), 2),
        ];

        assert_eq!(files_to_delete(&names, 3), [log_file_name(at(100), 0)]);
    }

    #[test]
    fn never_deletes_what_is_not_a_log_file_of_the_launcher() {
        let names = vec!["notes.txt".to_owned(), "latest.log".to_owned()];

        assert_eq!(files_to_delete(&names, 0), Vec::<String>::new());
    }

    #[test]
    fn keeps_everything_when_there_are_few() {
        let names = vec![log_file_name(at(1), 0), log_file_name(at(2), 0)];

        assert_eq!(files_to_delete(&names, 10), Vec::<String>::new());
    }
}
