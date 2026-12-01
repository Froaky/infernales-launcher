//! The recipes that ship with the launcher: the JSON files of `recipes/`, embedded at compile
//! time. Nothing is read from disk or from the network when the program runs, so a recipe can
//! only change through a reviewed change to the repository (`docs/RECETAS.md`).
//!
//! To add a recipe: create `recipes/<id>.json`, list it in [`SOURCES`], and run the tests (they
//! check that every file is listed, that each parses and that the identifiers do not repeat)
//! and `node scripts/check-recipes.mjs` (it needs the network and asks Modrinth whether every
//! mod exists).

use launcher_app::ports::RecipeCatalog;
use launcher_domain::mods::recipe::{Localized, Recipe, RecipeError};
use serde::Deserialize;

/// Every recipe file, in the order recipes are shown.
const SOURCES: [(&str, &str); 4] = [
    (
        "smooth-performance",
        include_str!("../../../recipes/smooth-performance.json"),
    ),
    ("shaders", include_str!("../../../recipes/shaders.json")),
    ("minimap", include_str!("../../../recipes/minimap.json")),
    (
        "quality-of-life",
        include_str!("../../../recipes/quality-of-life.json"),
    ),
];
/// The only version of the format there is.
const SCHEMA_VERSION: u32 = 1;

/// Why a recipe file is not valid.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RecipeFileError {
    /// The file is not JSON of the expected shape, or has another `schema_version`.
    #[error("the recipe file {0} is not in the expected format")]
    Malformed(String),
    /// The file does not hold a valid recipe.
    #[error("the recipe file {file} is not valid: {error}")]
    Invalid {
        /// The file.
        file: String,
        /// What is wrong.
        error: RecipeError,
    },
    /// The identifier of the recipe is not the name of its file.
    #[error("the recipe file {0} holds a recipe with another identifier")]
    IdentifierMismatch(String),
    /// Two files hold the same recipe.
    #[error("the recipe {0} appears twice")]
    Duplicate(String),
}

#[derive(Debug, Deserialize)]
struct TextFile {
    es: String,
    en: String,
}

#[derive(Debug, Deserialize)]
struct ModFile {
    slug: String,
    reason: TextFile,
}

#[derive(Debug, Deserialize)]
struct RecipeFile {
    schema_version: u32,
    id: String,
    name: TextFile,
    description: TextFile,
    mods: Vec<ModFile>,
}

impl From<TextFile> for Localized {
    fn from(text: TextFile) -> Self {
        Self {
            es: text.es,
            en: text.en,
        }
    }
}

/// Parses the text of one recipe file. `name` is the file name without extension.
///
/// # Errors
/// Returns a [`RecipeFileError`] when the text is not a valid recipe named `name`.
pub fn parse_recipe(name: &str, text: &str) -> Result<Recipe, RecipeFileError> {
    let file: RecipeFile =
        serde_json::from_str(text).map_err(|_| RecipeFileError::Malformed(name.to_owned()))?;
    if file.schema_version != SCHEMA_VERSION {
        return Err(RecipeFileError::Malformed(name.to_owned()));
    }
    if file.id != name {
        return Err(RecipeFileError::IdentifierMismatch(name.to_owned()));
    }
    let mods = file
        .mods
        .into_iter()
        .map(|entry| (entry.slug, entry.reason.into()))
        .collect();
    Recipe::new(&file.id, file.name.into(), file.description.into(), mods).map_err(|error| {
        RecipeFileError::Invalid {
            file: name.to_owned(),
            error,
        }
    })
}

/// The recipes embedded in the program.
#[derive(Debug, Clone)]
pub struct EmbeddedRecipes {
    recipes: Vec<Recipe>,
}

impl EmbeddedRecipes {
    /// Parses the embedded files.
    ///
    /// # Errors
    /// Returns a [`RecipeFileError`] for the first file that is not valid. The tests of this
    /// module make that impossible for what is released.
    pub fn load() -> Result<Self, RecipeFileError> {
        let mut recipes: Vec<Recipe> = Vec::with_capacity(SOURCES.len());
        for (name, text) in SOURCES {
            let recipe = parse_recipe(name, text)?;
            if recipes.iter().any(|other| other.id() == recipe.id()) {
                return Err(RecipeFileError::Duplicate(name.to_owned()));
            }
            recipes.push(recipe);
        }
        Ok(Self { recipes })
    }
}

impl RecipeCatalog for EmbeddedRecipes {
    fn recipes(&self) -> &[Recipe] {
        &self.recipes
    }
}

#[cfg(test)]
#[path = "recipes_tests.rs"]
mod tests;
