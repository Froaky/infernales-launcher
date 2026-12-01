//! Port: the recipes that ship with the launcher.

use launcher_domain::mods::recipe::Recipe;

/// The recipes, in the order they are shown. They are reviewed files of the repository
/// (`recipes/`) embedded in the program: nothing is read from disk or from the network.
pub trait RecipeCatalog: Sync {
    /// Every recipe.
    fn recipes(&self) -> &[Recipe];
}

impl<C: RecipeCatalog + ?Sized> RecipeCatalog for &C {
    fn recipes(&self) -> &[Recipe] {
        (**self).recipes()
    }
}
