//! The keys of the game's `options.txt` that tuning reads and writes.
//!
//! Only these four keys are ever touched. The adapter that writes the file keeps every other
//! line exactly as it is.

/// A key of `options.txt` that tuning may change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OptionKey {
    /// How many chunks around the player are drawn.
    RenderDistance,
    /// The frame rate limit (260 means unlimited).
    MaxFps,
    /// How many particles are shown.
    Particles,
    /// Fast, fancy or fabulous graphics.
    GraphicsMode,
}

impl OptionKey {
    /// Every key tuning touches.
    pub const ALL: [Self; 4] = [
        Self::RenderDistance,
        Self::MaxFps,
        Self::Particles,
        Self::GraphicsMode,
    ];

    /// The key as the game writes it in `options.txt`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::RenderDistance => "renderDistance",
            Self::MaxFps => "maxFps",
            Self::Particles => "particles",
            Self::GraphicsMode => "graphicsMode",
        }
    }

    /// The key called `name` in `options.txt`, or `None` for any other key.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|key| key.name() == name)
    }
}

/// The values the game has for the keys tuning cares about, as the text after the colon. A key
/// the game has not written yet is absent.
///
/// # Examples
///
/// ```
/// use launcher_domain::tuning::{GameOptions, OptionKey};
///
/// let options = GameOptions::from_pairs([("renderDistance", "12"), ("lang", "es_ar")]);
/// assert_eq!(options.get(OptionKey::RenderDistance), Some("12"));
/// assert_eq!(options.get(OptionKey::MaxFps), None);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameOptions {
    values: Vec<(OptionKey, String)>,
}

impl GameOptions {
    /// The options in `pairs`; pairs with a key tuning does not touch are left out, and the last
    /// value of a repeated key wins, as it does for the game.
    #[must_use]
    pub fn from_pairs<'a>(pairs: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        let mut options = Self::default();
        for (name, value) in pairs {
            let Some(key) = OptionKey::from_name(name) else {
                continue;
            };
            options.values.retain(|(known, _)| *known != key);
            options.values.push((key, value.to_owned()));
        }
        options
    }

    /// The value of `key`, if the game wrote one.
    #[must_use]
    pub fn get(&self, key: OptionKey) -> Option<&str> {
        self.values
            .iter()
            .find(|(known, _)| *known == key)
            .map(|(_, value)| value.as_str())
    }
}

/// One line to set in `options.txt`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionChange {
    /// The key.
    pub key: OptionKey,
    /// The text after the colon.
    pub value: String,
}
