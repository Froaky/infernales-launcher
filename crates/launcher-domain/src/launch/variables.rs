//! Replacing the `${name}` placeholders of Mojang's arguments.

use std::collections::BTreeMap;

use super::LaunchError;

const OPENING: &str = "${";
const CLOSING: char = '}';

/// One argument after its placeholders were replaced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Substituted {
    /// The final text.
    pub text: String,
    /// Whether a secret (the access token) went into it, so it must be hidden when shown.
    pub is_secret: bool,
}

#[derive(Debug, Clone)]
struct Value {
    text: String,
    is_secret: bool,
}

/// The values the placeholders of a command can take.
#[derive(Debug, Clone, Default)]
pub(crate) struct Variables {
    values: BTreeMap<&'static str, Value>,
}

impl Variables {
    /// Gives `name` a value that can be shown.
    pub fn set(&mut self, name: &'static str, text: impl Into<String>) {
        self.insert(name, text.into(), false);
    }

    /// Gives `name` a value that must be hidden when the command is shown.
    pub fn set_secret(&mut self, name: &'static str, text: impl Into<String>) {
        self.insert(name, text.into(), true);
    }

    fn insert(&mut self, name: &'static str, text: String, is_secret: bool) {
        self.values.insert(name, Value { text, is_secret });
    }

    /// Replaces every `${name}` of `template`. Text without a closing brace is kept as is.
    ///
    /// # Errors
    /// Returns [`LaunchError::MissingVariable`] for a placeholder without a value, so the game
    /// never receives a broken argument.
    pub fn substitute(&self, template: &str) -> Result<Substituted, LaunchError> {
        let mut text = String::with_capacity(template.len());
        let mut is_secret = false;
        let mut rest = template;
        while let Some(start) = rest.find(OPENING) {
            let after = &rest[start + OPENING.len()..];
            let Some(end) = after.find(CLOSING) else {
                break;
            };
            let name = &after[..end];
            let value = self
                .values
                .get(name)
                .ok_or_else(|| LaunchError::MissingVariable {
                    name: name.to_owned(),
                })?;
            text.push_str(&rest[..start]);
            text.push_str(&value.text);
            is_secret |= value.is_secret;
            rest = &after[end + CLOSING.len_utf8()..];
        }
        text.push_str(rest);
        Ok(Substituted { text, is_secret })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn variables() -> Variables {
        let mut variables = Variables::default();
        variables.set("auth_player_name", "Steve");
        variables.set("natives_directory", "/n");
        variables.set_secret("auth_access_token", "0");
        variables
    }

    #[test]
    fn replaces_placeholders_inside_a_longer_argument() {
        let result = variables()
            .substitute("-Djava.library.path=${natives_directory}/java")
            .unwrap();
        assert_eq!(result.text, "-Djava.library.path=/n/java");
        assert!(!result.is_secret);
    }

    #[test]
    fn replaces_several_placeholders_and_marks_secrets() {
        let result = variables()
            .substitute("${auth_player_name}:${auth_access_token}")
            .unwrap();
        assert_eq!(result.text, "Steve:0");
        assert!(result.is_secret);
    }

    #[test]
    fn keeps_text_without_placeholders_or_without_a_closing_brace() {
        let plain = " net.minecraft.client.main.Main ";
        assert_eq!(variables().substitute(plain).unwrap().text, plain);
        assert_eq!(variables().substitute("a${b").unwrap().text, "a${b");
    }

    #[test]
    fn refuses_a_placeholder_without_a_value() {
        assert_eq!(
            variables().substitute("--width ${resolution_width}"),
            Err(LaunchError::MissingVariable {
                name: "resolution_width".to_owned()
            })
        );
    }
}
