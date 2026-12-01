use super::*;

fn parse_words(line: &str) -> Result<ModsCommand, UsageError> {
    parse(line.split_whitespace().map(str::to_owned))
}

fn id(raw: &str) -> ProjectId {
    ProjectId::parse(raw).unwrap()
}

#[test]
fn searches_with_several_words_and_an_order() {
    let command =
        parse_words("search shader pack --instance Survival --sort downloads --limit 5").unwrap();

    assert_eq!(command.instance.as_deref(), Some("Survival"));
    assert_eq!(
        command.action,
        ModsAction::Search {
            text: "shader pack".to_owned(),
            order: SortOrder::Downloads,
            offset: 0,
            limit: 5
        }
    );
}

#[test]
fn installs_projects_or_a_recipe_but_not_both() {
    let projects = parse_words("install iris sodium --instance a1").unwrap();
    let recipe = parse_words("install --recipe shaders --instance a1").unwrap();

    assert_eq!(
        projects.action,
        ModsAction::Request {
            request: ModRequest::Projects(vec![id("iris"), id("sodium")]),
            dry_run: false
        }
    );
    assert_eq!(
        recipe.action,
        ModsAction::Request {
            request: ModRequest::Recipe("shaders".to_owned()),
            dry_run: false
        }
    );
    assert!(parse_words("install iris --recipe shaders --instance a1").is_err());
    assert!(parse_words("install --instance a1").is_err());
}

#[test]
fn plan_is_an_install_that_only_shows_the_plan() {
    let command = parse_words("plan iris --instance a1").unwrap();

    assert!(matches!(
        command.action,
        ModsAction::Request { dry_run: true, .. }
    ));
    let dry = parse_words("install iris --instance a1 --dry-run").unwrap();
    assert!(matches!(
        dry.action,
        ModsAction::Request { dry_run: true, .. }
    ));
}

#[test]
fn updates_everything_or_the_named_projects() {
    let all = parse_words("update --instance a1").unwrap();
    let some = parse_words("update iris --instance a1").unwrap();

    assert_eq!(
        all.action,
        ModsAction::Request {
            request: ModRequest::Updates(UpdateScope::All),
            dry_run: false
        }
    );
    assert_eq!(
        some.action,
        ModsAction::Request {
            request: ModRequest::Updates(UpdateScope::Projects(vec![id("iris")])),
            dry_run: false
        }
    );
}

#[test]
fn removes_projects_with_or_without_their_orphans() {
    let keep = parse_words("remove iris --instance a1").unwrap();
    let orphans = parse_words("remove iris --orphans --instance a1").unwrap();

    assert_eq!(
        keep.action,
        ModsAction::Remove {
            projects: vec![id("iris")],
            orphans: OrphanPolicy::Keep
        }
    );
    assert!(matches!(
        orphans.action,
        ModsAction::Remove {
            orphans: OrphanPolicy::Remove,
            ..
        }
    ));
    assert!(parse_words("remove --instance a1").is_err());
}

#[test]
fn lists_and_recipes_take_no_words_and_recipes_needs_no_instance() {
    assert_eq!(
        parse_words("list --instance a1").unwrap().action,
        ModsAction::List
    );
    assert_eq!(parse_words("recipes").unwrap().action, ModsAction::Recipes);
    assert!(parse_words("list extra --instance a1").is_err());
}

#[test]
fn everything_else_needs_an_instance() {
    for line in [
        "list",
        "search sodium",
        "install iris",
        "remove iris",
        "update",
    ] {
        assert_eq!(
            parse_words(line),
            Err(UsageError("missing `--instance <id or name>`".to_owned())),
            "{line}"
        );
    }
}

#[test]
fn reads_the_data_folder() {
    let command = parse_words("recipes --dir /tmp/data").unwrap();

    assert_eq!(command.dir, Some(PathBuf::from("/tmp/data")));
}

#[test]
fn refuses_what_it_does_not_understand() {
    for line in [
        "",
        "frobnicate --instance a1",
        "install iris --instance a1 --nope",
        "install ../etc --instance a1",
        "search x --instance a1 --sort loudest",
        "search x --instance a1 --limit many",
        "search x --instance",
    ] {
        assert!(parse_words(line).is_err(), "{line}");
    }
}
