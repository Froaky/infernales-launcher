//! The reason behind a decision, as a translation key the interface fills in.

/// Why a rule decided what it did: a key of the translation files and the values that fill its
/// placeholders. The core never writes the sentence itself.
///
/// # Examples
///
/// ```
/// use launcher_domain::tuning::Reason;
///
/// let reason = Reason::new("tuning.tier.memory_low").with("memory_gb", 4.to_string());
/// assert_eq!(reason.key, "tuning.tier.memory_low");
/// assert_eq!(reason.params, [("memory_gb", "4".to_owned())]);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reason {
    /// The translation key.
    pub key: &'static str,
    /// The placeholders of the translation, by name.
    pub params: Vec<(&'static str, String)>,
}

impl Reason {
    /// A reason without placeholders.
    #[must_use]
    pub fn new(key: &'static str) -> Self {
        Self {
            key,
            params: Vec::new(),
        }
    }

    /// This reason with one more placeholder.
    #[must_use]
    pub fn with(mut self, name: &'static str, value: String) -> Self {
        self.params.push((name, value));
        self
    }
}
