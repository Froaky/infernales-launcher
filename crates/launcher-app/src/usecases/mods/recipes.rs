//! Use case: the recipes the player can pick.

use launcher_domain::mods::recipe::Recipe;

use crate::ports::RecipeCatalog;

/// Lists the recipes that ship with the launcher. Nothing is read from disk or the network.
pub struct ListRecipes<C> {
    catalog: C,
}

impl<C: RecipeCatalog> ListRecipes<C> {
    /// The use case over `catalog`.
    #[must_use]
    pub fn new(catalog: C) -> Self {
        Self { catalog }
    }

    /// Every recipe, in the order they are shown.
    #[must_use]
    pub fn execute(&self) -> &[Recipe] {
        self.catalog.recipes()
    }
}
