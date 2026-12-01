//! Recipes: a goal the player picks ("play smoother", "shaders", "minimap") that installs
//! several mods at once. The recipes are reviewed files of the repository (`recipes/`); this
//! module only holds what a valid one looks like, so a malformed recipe cannot exist.

use std::collections::HashSet;

use crate::settings::Language;

use super::ids::ProjectId;

/// Most mods a recipe may install. A recipe is a handful of mods, not a modpack.
pub const MAX_RECIPE_MODS: usize = 16;
/// Longest recipe identifier.
const MAX_ID_LEN: usize = 40;

/// Why a recipe is not valid.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RecipeError {
    /// The identifier is not 3 to 40 lowercase letters, digits or `-`, starting with a letter.
    #[error("the recipe id {0:?} is not valid")]
    InvalidId(String),
    /// A text is empty in one of the languages.
    #[error("the recipe {0} has an empty text")]
    EmptyText(String),
    /// The recipe has no mods, or more than [`MAX_RECIPE_MODS`].
    #[error("the recipe {0} must have between 1 and {MAX_RECIPE_MODS} mods")]
    WrongNumberOfMods(String),
    /// A mod is not named by a slug of lowercase letters, digits, `-` and `_`.
    #[error("the recipe {recipe} names a mod with an invalid slug {slug:?}")]
    InvalidSlug {
        /// The recipe.
        recipe: String,
        /// The slug.
        slug: String,
    },
    /// The same mod appears twice.
    #[error("the recipe {recipe} lists the mod {slug} twice")]
    DuplicateMod {
        /// The recipe.
        recipe: String,
        /// The slug.
        slug: String,
    },
}

/// A text in each language the interface speaks. Neither may be empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Localized {
    /// Spanish.
    pub es: String,
    /// English.
    pub en: String,
}

impl Localized {
    /// The text in `language`.
    #[must_use]
    pub fn in_language(&self, language: Language) -> &str {
        match language {
            Language::Spanish => &self.es,
            Language::English => &self.en,
        }
    }

    fn is_complete(&self) -> bool {
        !self.es.trim().is_empty() && !self.en.trim().is_empty()
    }
}

/// A mod of a recipe: the slug of its project and why the recipe wants it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeMod {
    /// The slug of the project in the mod source.
    pub slug: ProjectId,
    /// What it brings, in plain words.
    pub reason: Localized,
}

/// A valid recipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recipe {
    id: String,
    name: Localized,
    description: Localized,
    mods: Vec<RecipeMod>,
}

impl Recipe {
    /// Checks and builds a recipe.
    ///
    /// # Errors
    /// Returns the first [`RecipeError`] found: the id, the texts, the number of mods and
    /// every slug (well formed, and listed once).
    pub fn new(
        id: &str,
        name: Localized,
        description: Localized,
        mods: Vec<(String, Localized)>,
    ) -> Result<Self, RecipeError> {
        if !is_valid_id(id) {
            return Err(RecipeError::InvalidId(id.to_owned()));
        }
        let texts = [&name, &description].into_iter();
        if !texts
            .chain(mods.iter().map(|(_, reason)| reason))
            .all(Localized::is_complete)
        {
            return Err(RecipeError::EmptyText(id.to_owned()));
        }
        if mods.is_empty() || mods.len() > MAX_RECIPE_MODS {
            return Err(RecipeError::WrongNumberOfMods(id.to_owned()));
        }
        Ok(Self {
            id: id.to_owned(),
            name,
            description,
            mods: check_mods(id, mods)?,
        })
    }

    /// The identifier, which names the file in `recipes/`.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The name to show.
    #[must_use]
    pub fn name(&self) -> &Localized {
        &self.name
    }

    /// What the recipe is for.
    #[must_use]
    pub fn description(&self) -> &Localized {
        &self.description
    }

    /// The mods, in the order the recipe lists them.
    #[must_use]
    pub fn mods(&self) -> &[RecipeMod] {
        &self.mods
    }
}

/// Every slug must be well formed and listed once.
fn check_mods(recipe: &str, mods: Vec<(String, Localized)>) -> Result<Vec<RecipeMod>, RecipeError> {
    let mut seen = HashSet::new();
    let mut checked = Vec::with_capacity(mods.len());
    for (slug, reason) in mods {
        let invalid = || RecipeError::InvalidSlug {
            recipe: recipe.to_owned(),
            slug: slug.clone(),
        };
        if slug.chars().any(|c| c.is_ascii_uppercase()) {
            return Err(invalid());
        }
        let parsed = ProjectId::parse(&slug).map_err(|_| invalid())?;
        if !seen.insert(slug.clone()) {
            return Err(RecipeError::DuplicateMod {
                recipe: recipe.to_owned(),
                slug,
            });
        }
        checked.push(RecipeMod {
            slug: parsed,
            reason,
        });
    }
    Ok(checked)
}

fn is_valid_id(id: &str) -> bool {
    let starts_with_letter = id.chars().next().is_some_and(|c| c.is_ascii_lowercase());
    starts_with_letter
        && (3..=MAX_ID_LEN).contains(&id.len())
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(raw: &str) -> Localized {
        Localized {
            es: format!("{raw} (es)"),
            en: format!("{raw} (en)"),
        }
    }

    fn recipe(id: &str, slugs: &[&str]) -> Result<Recipe, RecipeError> {
        let mods = slugs
            .iter()
            .map(|slug| ((*slug).to_owned(), text("why")))
            .collect();
        Recipe::new(id, text("name"), text("description"), mods)
    }

    #[test]
    fn builds_a_recipe_and_keeps_the_order_of_its_mods() {
        let built = recipe("smooth-game", &["sodium", "lithium", "ferrite-core"]).unwrap();

        let slugs: Vec<_> = built.mods().iter().map(|m| m.slug.to_string()).collect();
        assert_eq!(slugs, ["sodium", "lithium", "ferrite-core"]);
        assert_eq!(built.id(), "smooth-game");
        assert_eq!(built.name().in_language(Language::English), "name (en)");
        assert_eq!(
            built.description().in_language(Language::Spanish),
            "description (es)"
        );
    }

    #[test]
    fn rejects_a_bad_id() {
        for id in [
            "",
            "ab",
            "Smooth",
            "1smooth",
            "smooth_game",
            "smooth game",
            "../x",
        ] {
            assert_eq!(
                recipe(id, &["a"]),
                Err(RecipeError::InvalidId(id.to_owned())),
                "{id}"
            );
        }
        assert!(recipe(&"a".repeat(MAX_ID_LEN + 1), &["a"]).is_err());
    }

    #[test]
    fn rejects_a_text_missing_in_one_language() {
        let blank = Localized {
            es: "hola".to_owned(),
            en: "  ".to_owned(),
        };
        let mods = vec![("sodium".to_owned(), text("why"))];
        assert_eq!(
            Recipe::new("smooth", blank.clone(), text("d"), mods.clone()),
            Err(RecipeError::EmptyText("smooth".to_owned()))
        );
        let reasons = vec![("sodium".to_owned(), blank)];
        assert_eq!(
            Recipe::new("smooth", text("n"), text("d"), reasons),
            Err(RecipeError::EmptyText("smooth".to_owned()))
        );
    }

    #[test]
    fn rejects_no_mods_and_too_many() {
        assert_eq!(
            recipe("smooth", &[]),
            Err(RecipeError::WrongNumberOfMods("smooth".to_owned()))
        );
        let many: Vec<String> = (0..=MAX_RECIPE_MODS).map(|n| format!("mod{n}")).collect();
        let many: Vec<&str> = many.iter().map(String::as_str).collect();
        assert_eq!(
            recipe("smooth", &many),
            Err(RecipeError::WrongNumberOfMods("smooth".to_owned()))
        );
    }

    #[test]
    fn rejects_malformed_slugs() {
        for slug in ["Sodium", "a/b", "a b", "", "é"] {
            assert!(
                matches!(
                    recipe("smooth", &[slug]),
                    Err(RecipeError::InvalidSlug { .. })
                ),
                "{slug}"
            );
        }
    }

    #[test]
    fn rejects_a_mod_listed_twice() {
        assert_eq!(
            recipe("smooth", &["sodium", "lithium", "sodium"]),
            Err(RecipeError::DuplicateMod {
                recipe: "smooth".to_owned(),
                slug: "sodium".to_owned()
            })
        );
    }
}
