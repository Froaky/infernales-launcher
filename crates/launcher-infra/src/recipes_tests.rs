use std::collections::HashSet;
use std::path::Path;

use launcher_domain::mods::recipe::MAX_RECIPE_MODS;
use launcher_domain::settings::Language;

use super::*;

fn valid(extra: &str) -> String {
    format!(
        r#"{{"schema_version":1,"id":"my-recipe","name":{{"es":"n","en":"n"}},
        "description":{{"es":"d","en":"d"}},
        "mods":[{{"slug":"sodium","reason":{{"es":"r","en":"r"}}}}]{extra}}}"#
    )
}

#[test]
fn every_embedded_recipe_parses_and_there_are_at_least_four() {
    let recipes = EmbeddedRecipes::load().unwrap();

    assert!(recipes.recipes().len() >= 4);
    for recipe in recipes.recipes() {
        assert!(
            (1..=MAX_RECIPE_MODS).contains(&recipe.mods().len()),
            "{}",
            recipe.id()
        );
        for text in [recipe.name(), recipe.description()] {
            for language in [Language::Spanish, Language::English] {
                assert_ne!(text.in_language(language).len(), 0);
            }
        }
    }
}

#[test]
fn identifiers_and_mod_slugs_do_not_repeat_and_are_well_formed() {
    let recipes = EmbeddedRecipes::load().unwrap();
    let mut ids = HashSet::new();

    for recipe in recipes.recipes() {
        assert!(
            ids.insert(recipe.id().to_owned()),
            "{} is repeated",
            recipe.id()
        );
        let mut slugs = HashSet::new();
        for entry in recipe.mods() {
            let slug = entry.slug.as_str();
            assert!(
                slugs.insert(slug),
                "{slug} is listed twice in {}",
                recipe.id()
            );
            assert_eq!(slug, slug.to_ascii_lowercase());
            assert!(slug.len() >= 3, "{slug}");
        }
    }
}

#[test]
fn every_file_of_the_recipes_folder_is_embedded_and_nothing_else_is_there() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../recipes");
    let mut on_disk: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    on_disk.sort();
    let mut embedded: Vec<String> = SOURCES
        .iter()
        .map(|(name, _)| format!("{name}.json"))
        .collect();
    embedded.sort();

    assert_eq!(on_disk, embedded);
}

#[test]
fn the_order_of_the_recipes_is_the_order_they_are_listed_in() {
    let recipes = EmbeddedRecipes::load().unwrap();

    let ids: Vec<_> = recipes.recipes().iter().map(Recipe::id).collect();
    assert_eq!(
        ids,
        [
            "smooth-performance",
            "shaders",
            "minimap",
            "quality-of-life"
        ]
    );
}

#[test]
fn shaders_need_iris_and_sodium() {
    let recipes = EmbeddedRecipes::load().unwrap();

    let shaders = recipes
        .recipes()
        .iter()
        .find(|r| r.id() == "shaders")
        .unwrap();

    let slugs: Vec<_> = shaders.mods().iter().map(|m| m.slug.as_str()).collect();
    assert_eq!(slugs, ["iris", "sodium"]);
}

#[test]
fn accepts_a_valid_file() {
    assert!(parse_recipe("my-recipe", &valid("")).is_ok());
}

#[test]
fn refuses_a_file_that_is_not_what_it_says() {
    let other_version = valid("").replace("\"schema_version\":1", "\"schema_version\":2");
    let unknown_field_type = valid("").replace("\"mods\":[", "\"mods\":{\"x\":[");
    assert_eq!(
        parse_recipe("my-recipe", "not json"),
        Err(RecipeFileError::Malformed("my-recipe".to_owned()))
    );
    assert_eq!(
        parse_recipe("my-recipe", &other_version),
        Err(RecipeFileError::Malformed("my-recipe".to_owned()))
    );
    assert!(parse_recipe("my-recipe", &unknown_field_type).is_err());
    assert_eq!(
        parse_recipe("another-name", &valid("")),
        Err(RecipeFileError::IdentifierMismatch(
            "another-name".to_owned()
        ))
    );
}

#[test]
fn refuses_a_recipe_the_domain_considers_invalid() {
    let bad_slug = valid("").replace("sodium", "Sodium");

    let result = parse_recipe("my-recipe", &bad_slug);

    assert!(matches!(
        result,
        Err(RecipeFileError::Invalid {
            error: RecipeError::InvalidSlug { .. },
            ..
        })
    ));
}

#[test]
fn the_recipe_that_my_pc_suggests_ships_with_the_launcher() {
    // `launcher_domain::tuning` names this recipe; the rule and the file must stay in step.
    let recipes = EmbeddedRecipes::load().unwrap();

    assert!(
        recipes
            .recipes()
            .iter()
            .any(|recipe| recipe.id() == launcher_domain::tuning::PERFORMANCE_RECIPE)
    );
}
