//! Extra JVM arguments an instance adds to the launch command.
//!
//! The list is kept as separate arguments, never as one text to split later, so an argument
//! with a space inside (`-Dname=a b`) stays one argument. Memory is not chosen here: `-Xmx` and
//! `-Xms` belong to [`Memory`](super::Memory), and a second source for them would fight it.

/// Extra JVM arguments, validated: a short list of short, single-line, non-empty arguments
/// that do not set the memory.
///
/// # Examples
///
/// ```
/// use launcher_domain::launch::{JvmArguments, JvmArgumentsError};
///
/// let extra = JvmArguments::parse(["-XX:+UseG1GC", " -Dname=a b "]).unwrap();
/// assert_eq!(extra.as_slice(), ["-XX:+UseG1GC", "-Dname=a b"]);
/// assert_eq!(
///     JvmArguments::parse(["-Xmx4G"]),
///     Err(JvmArgumentsError::MemoryFlag { argument: "-Xmx4G".to_owned() })
/// );
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JvmArguments(Vec<String>);

/// Prefixes the memory settings own. The JVM reads options case-sensitively.
const MEMORY_PREFIXES: [&str; 2] = ["-Xmx", "-Xms"];

impl JvmArguments {
    /// Most arguments accepted.
    pub const MAX_COUNT: usize = 32;
    /// Longest argument accepted, in characters.
    pub const MAX_LENGTH: usize = 256;

    /// Validates `arguments`, removing the spaces around each one.
    ///
    /// # Errors
    /// Returns the first [`JvmArgumentsError`] found.
    pub fn parse<I, S>(arguments: I) -> Result<Self, JvmArgumentsError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut accepted = Vec::new();
        for raw in arguments {
            if accepted.len() == Self::MAX_COUNT {
                return Err(JvmArgumentsError::TooMany {
                    max: Self::MAX_COUNT,
                });
            }
            accepted.push(validate(raw.as_ref())?);
        }
        Ok(Self(accepted))
    }

    /// The arguments, in order.
    #[must_use]
    pub fn as_slice(&self) -> &[String] {
        &self.0
    }

    /// Whether there are none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

fn validate(raw: &str) -> Result<String, JvmArgumentsError> {
    // Checked before trimming, so a trailing line break is refused instead of silently
    // dropped: control characters include the line breaks that would split one argument.
    if raw.chars().any(char::is_control) {
        return Err(JvmArgumentsError::ControlCharacter);
    }
    let argument = raw.trim();
    if argument.is_empty() {
        return Err(JvmArgumentsError::Empty);
    }
    if argument.chars().count() > JvmArguments::MAX_LENGTH {
        return Err(JvmArgumentsError::TooLong {
            max: JvmArguments::MAX_LENGTH,
        });
    }
    if MEMORY_PREFIXES
        .iter()
        .any(|prefix| argument.starts_with(prefix))
    {
        return Err(JvmArgumentsError::MemoryFlag {
            argument: argument.to_owned(),
        });
    }
    Ok(argument.to_owned())
}

/// Why a list of JVM arguments is not accepted.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum JvmArgumentsError {
    /// An argument has nothing but spaces.
    #[error("a JVM argument is empty")]
    Empty,
    /// An argument is longer than allowed.
    #[error("a JVM argument has more than {max} characters")]
    TooLong {
        /// The limit.
        max: usize,
    },
    /// An argument has a control character, such as a line break.
    #[error("a JVM argument cannot contain control characters or line breaks")]
    ControlCharacter,
    /// An argument sets the memory, which is chosen apart.
    #[error("{argument} sets the memory, which is chosen with the memory setting")]
    MemoryFlag {
        /// The refused argument.
        argument: String,
    },
    /// More arguments than allowed.
    #[error("there are more than {max} JVM arguments")]
    TooMany {
        /// The limit.
        max: usize,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_arguments_in_order_without_the_spaces_around_them() {
        let extra = JvmArguments::parse([" -XX:+UseG1GC", "-Dname=a b "]).unwrap();
        assert_eq!(extra.as_slice(), ["-XX:+UseG1GC", "-Dname=a b"]);
    }

    #[test]
    fn accepts_no_arguments() {
        let none = JvmArguments::parse(Vec::<String>::new()).unwrap();
        assert!(none.is_empty());
        assert_eq!(none, JvmArguments::default());
    }

    #[test]
    fn refuses_an_empty_argument() {
        assert_eq!(
            JvmArguments::parse(["-a", ""]),
            Err(JvmArgumentsError::Empty)
        );
        assert_eq!(JvmArguments::parse(["   "]), Err(JvmArgumentsError::Empty));
    }

    #[test]
    fn refuses_line_breaks_and_other_control_characters() {
        for raw in [
            "-Da=1\n-Db=2",
            "-Da=1\r",
            "-Da=\t1",
            "-Da\u{0}",
            "-Da\u{7f}",
        ] {
            assert_eq!(
                JvmArguments::parse([raw]),
                Err(JvmArgumentsError::ControlCharacter),
                "{raw:?}"
            );
        }
    }

    #[test]
    fn refuses_memory_flags_because_memory_is_chosen_apart() {
        for raw in ["-Xmx4G", "-Xms1G", " -Xmx512M", "-Xmx"] {
            assert!(
                matches!(
                    JvmArguments::parse([raw]),
                    Err(JvmArgumentsError::MemoryFlag { .. })
                ),
                "{raw:?}"
            );
        }
        // Other -X options are not about the memory the launcher manages.
        assert!(JvmArguments::parse(["-Xss1M", "-XX:MaxGCPauseMillis=50"]).is_ok());
    }

    #[test]
    fn limits_the_length_of_an_argument() {
        let longest = format!("-D{}", "a".repeat(JvmArguments::MAX_LENGTH - 2));
        assert!(JvmArguments::parse([longest.as_str()]).is_ok());
        let too_long = format!("{longest}a");
        assert_eq!(
            JvmArguments::parse([too_long.as_str()]),
            Err(JvmArgumentsError::TooLong {
                max: JvmArguments::MAX_LENGTH
            })
        );
    }

    #[test]
    fn limits_the_number_of_arguments() {
        let at_the_limit = vec!["-Da"; JvmArguments::MAX_COUNT];
        assert!(JvmArguments::parse(&at_the_limit).is_ok());
        let over = vec!["-Da"; JvmArguments::MAX_COUNT + 1];
        assert_eq!(
            JvmArguments::parse(&over),
            Err(JvmArgumentsError::TooMany {
                max: JvmArguments::MAX_COUNT
            })
        );
    }
}
