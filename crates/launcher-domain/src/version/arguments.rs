//! Game and JVM arguments of a version, in both of Mojang's formats.
//!
//! Placeholders such as `${auth_player_name}` are kept as written; replacing them is part of
//! building the launch command.

use super::rules::{Environment, Rule, is_allowed};

/// One entry of an argument list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Argument {
    /// Always used.
    Plain(String),
    /// Used only when `rules` allow it; then every value is added in order.
    Conditional {
        /// When the values are used.
        rules: Vec<Rule>,
        /// The values, such as `["--width", "${resolution_width}"]`.
        values: Vec<String>,
    },
}

/// Which of Mojang's formats the arguments came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgumentFormat {
    /// `minecraftArguments`, a single text with game arguments only (up to 1.12). The launcher
    /// supplies the JVM arguments itself.
    Legacy,
    /// `arguments.game` and `arguments.jvm`, with conditional entries (1.13 and later).
    Modern,
}

/// The game and JVM argument lists of a version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arguments {
    /// The format they came from. It decides how inheritance combines them.
    pub format: ArgumentFormat,
    /// Arguments for the game's main class.
    pub game: Vec<Argument>,
    /// Arguments for the Java virtual machine. Always empty in the legacy format.
    pub jvm: Vec<Argument>,
}

impl Arguments {
    /// Builds legacy arguments from the `minecraftArguments` text, split on whitespace.
    #[must_use]
    pub fn from_legacy(text: &str) -> Self {
        Self {
            format: ArgumentFormat::Legacy,
            game: text
                .split_whitespace()
                .map(|value| Argument::Plain(value.to_owned()))
                .collect(),
            jvm: Vec::new(),
        }
    }

    /// Empty arguments in the modern format.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            format: ArgumentFormat::Modern,
            game: Vec::new(),
            jvm: Vec::new(),
        }
    }

    /// The game arguments that apply in `environment`, in order.
    #[must_use]
    pub fn game_for(&self, environment: &Environment) -> Vec<&str> {
        select(&self.game, environment)
    }

    /// The JVM arguments that apply in `environment`, in order.
    #[must_use]
    pub fn jvm_for(&self, environment: &Environment) -> Vec<&str> {
        select(&self.jvm, environment)
    }
}

fn select<'a>(arguments: &'a [Argument], environment: &Environment) -> Vec<&'a str> {
    arguments
        .iter()
        .flat_map(|argument| match argument {
            Argument::Plain(value) => std::slice::from_ref(value),
            Argument::Conditional { rules, values } if is_allowed(rules, environment) => {
                values.as_slice()
            }
            Argument::Conditional { .. } => &[],
        })
        .map(String::as_str)
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::version::rules::{Arch, OsName, RuleAction};

    fn resolution_rule() -> Vec<Rule> {
        vec![Rule {
            action: RuleAction::Allow,
            os: None,
            features: BTreeMap::from([("has_custom_resolution".to_owned(), true)]),
        }]
    }

    fn modern() -> Arguments {
        Arguments {
            format: ArgumentFormat::Modern,
            game: vec![
                Argument::Plain("--username".to_owned()),
                Argument::Plain("${auth_player_name}".to_owned()),
                Argument::Conditional {
                    rules: resolution_rule(),
                    values: vec!["--width".to_owned(), "${resolution_width}".to_owned()],
                },
            ],
            jvm: Vec::new(),
        }
    }

    #[test]
    fn splits_legacy_text_into_plain_game_arguments() {
        let arguments = Arguments::from_legacy("--username ${auth_player_name}  --demo");
        let linux = Environment::new(OsName::Linux, Arch::X86_64);

        assert_eq!(arguments.format, ArgumentFormat::Legacy);
        assert_eq!(
            arguments.game_for(&linux),
            ["--username", "${auth_player_name}", "--demo"]
        );
        assert_eq!(arguments.jvm_for(&linux), Vec::<&str>::new());
    }

    #[test]
    fn skips_conditional_values_whose_rules_do_not_allow_them() {
        let linux = Environment::new(OsName::Linux, Arch::X86_64);
        assert_eq!(
            modern().game_for(&linux),
            ["--username", "${auth_player_name}"]
        );
    }

    #[test]
    fn adds_every_value_of_an_allowed_conditional_entry() {
        let mut environment = Environment::new(OsName::Linux, Arch::X86_64);
        environment
            .features
            .insert("has_custom_resolution".to_owned());

        assert_eq!(
            modern().game_for(&environment),
            [
                "--username",
                "${auth_player_name}",
                "--width",
                "${resolution_width}"
            ]
        );
    }
}
