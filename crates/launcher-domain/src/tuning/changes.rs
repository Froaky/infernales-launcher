//! The exact changes the rows a player ticked amount to.

use super::{OptionChange, Recommendation, Setting, SettingValue, TuningPlan};
use crate::launch::{JvmArguments, JvmArgumentsError, Memory, MemoryError};

/// What applying some rows of a plan changes, split by where each change is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TuningChanges {
    /// The new memory of the instance, when the memory row was chosen.
    pub memory: Option<Memory>,
    /// The new extra JVM arguments of the instance, when that row was chosen.
    pub jvm_arguments: Option<JvmArguments>,
    /// The lines to set in `options.txt`.
    pub options: Vec<OptionChange>,
    /// The recipe of mods the player chose to be offered. Applying never installs it: it goes
    /// through the mods flow, which asks for confirmation.
    pub mod_recipe: Option<&'static str>,
    /// The settings that are written, in the order of the plan. Rows that would change nothing,
    /// rows that cannot be applied to the instance, and the mods (which are only offered) are
    /// not here.
    pub settings: Vec<Setting>,
}

/// A recommended value the instance would not accept. The rules only produce valid values, so
/// this is a guard, not an expected failure.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TuningValueError {
    /// The recommended memory is outside the accepted range.
    #[error(transparent)]
    Memory(#[from] MemoryError),
    /// The recommended JVM arguments are not valid.
    #[error(transparent)]
    JvmArguments(#[from] JvmArgumentsError),
}

impl TuningChanges {
    /// The changes of the rows of `plan` whose setting is in `chosen`. Rows that do not change
    /// anything or cannot be applied are skipped, so applying twice does nothing the second
    /// time.
    ///
    /// # Errors
    /// Returns [`TuningValueError`] if a recommended value is not valid for an instance.
    pub fn select(plan: &TuningPlan, chosen: &[Setting]) -> Result<Self, TuningValueError> {
        let mut changes = Self {
            memory: None,
            jvm_arguments: None,
            options: Vec::new(),
            mod_recipe: None,
            settings: Vec::new(),
        };
        for row in plan
            .recommendations
            .iter()
            .filter(|row| chosen.contains(&row.setting) && row.is_change())
        {
            changes.add(row)?;
        }
        Ok(changes)
    }

    /// Whether nothing would be written. The mods may still be offered.
    #[must_use]
    pub fn writes_nothing(&self) -> bool {
        self.settings.is_empty()
    }

    /// Whether `instance.json` has to be written.
    #[must_use]
    pub fn changes_the_instance(&self) -> bool {
        self.memory.is_some() || self.jvm_arguments.is_some()
    }

    fn add(&mut self, row: &Recommendation) -> Result<(), TuningValueError> {
        match &row.recommended {
            SettingValue::Megabytes(megabytes) => {
                self.memory = Some(Memory::with_maximum(*megabytes)?);
            }
            SettingValue::JvmArguments(arguments) => {
                self.jvm_arguments = Some(JvmArguments::parse(arguments)?);
            }
            SettingValue::ModRecipe(recipe) => {
                self.mod_recipe = Some(recipe);
                return Ok(());
            }
            SettingValue::Chunks(_)
            | SettingValue::FramesPerSecond(_)
            | SettingValue::Particles(_)
            | SettingValue::Graphics(_) => self.options.extend(row.option_change()),
        }
        self.settings.push(row.setting);
        Ok(())
    }
}
