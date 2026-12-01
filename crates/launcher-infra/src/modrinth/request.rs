//! The addresses of the Modrinth API. Every value that goes in one is percent-encoded as a
//! path segment or a query value, so an identifier or a search text can never add slashes,
//! other parameters or another host.

use launcher_domain::loader::LoaderKind;
use launcher_domain::mods::ModTarget;
use launcher_domain::mods::search::{ModSearch, SortOrder};
use reqwest::Url;

/// Where the versioned API starts.
const API_ROOT: &str = "https://api.modrinth.com/v2";

/// `API_ROOT` followed by `segments`, each encoded as one path segment, and the query pairs.
pub(super) fn url(segments: &[&str], query: &[(&str, String)]) -> Option<Url> {
    if segments
        .iter()
        .any(|segment| matches!(*segment, "" | "." | ".."))
    {
        return None;
    }
    let mut url = Url::parse(API_ROOT).ok()?;
    url.path_segments_mut().ok()?.extend(segments);
    if !query.is_empty() {
        let mut pairs = url.query_pairs_mut();
        for (name, value) in query {
            pairs.append_pair(name, value);
        }
    }
    Some(url)
}

/// How Modrinth names a loader. `None` for vanilla: it has no mods.
pub(super) fn loader_name(kind: LoaderKind) -> Option<&'static str> {
    match kind {
        LoaderKind::Fabric => Some("fabric"),
        LoaderKind::Vanilla => None,
    }
}

/// How Modrinth names the order of a search.
fn index_name(order: SortOrder) -> &'static str {
    match order {
        SortOrder::Relevance => "relevance",
        SortOrder::Downloads => "downloads",
        SortOrder::Follows => "follows",
        SortOrder::Newest => "newest",
        SortOrder::Updated => "updated",
    }
}

/// A JSON array of strings, the way Modrinth takes lists in a query: `["a","b"]`.
pub(super) fn json_list<'a>(items: impl IntoIterator<Item = &'a str>) -> String {
    let items: Vec<&str> = items.into_iter().collect();
    serde_json::to_string(&items).unwrap_or_else(|_| "[]".to_owned())
}

/// The search of `search`: mods only, for the Minecraft version and loader of its target.
pub(super) fn search_url(search: &ModSearch) -> Option<Url> {
    let loader = loader_name(search.target.loader)?;
    let facets = [
        ["project_type:mod".to_owned()],
        [format!("versions:{}", search.target.game)],
        [format!("categories:{loader}")],
    ];
    let facets = serde_json::to_string(&facets).ok()?;
    url(
        &["search"],
        &[
            ("query", search.text.clone()),
            ("facets", facets),
            ("index", index_name(search.order).to_owned()),
            ("offset", search.offset.to_string()),
            ("limit", search.limit.to_string()),
        ],
    )
}

/// The versions of `project` for `target`, without their changelogs, which can be long.
pub(super) fn project_versions_url(project: &str, target: &ModTarget) -> Option<Url> {
    let loader = loader_name(target.loader)?;
    url(
        &["project", project, "version"],
        &[
            ("game_versions", json_list([target.game.as_str()])),
            ("loaders", json_list([loader])),
            ("include_changelog", "false".to_owned()),
        ],
    )
}

#[cfg(test)]
mod tests {
    use launcher_domain::version::VersionId;

    use super::*;

    fn target() -> ModTarget {
        ModTarget::new(VersionId::parse("1.20.1").unwrap(), LoaderKind::Fabric).unwrap()
    }

    #[test]
    fn a_segment_can_never_add_a_path_or_a_query() {
        let hostile = url(&["project", "a/b?x=1#c", "version"], &[]).unwrap();

        assert_eq!(
            hostile.as_str(),
            "https://api.modrinth.com/v2/project/a%2Fb%3Fx=1%23c/version"
        );
        assert_eq!(hostile.host_str(), Some("api.modrinth.com"));
    }

    #[test]
    fn refuses_segments_the_url_rules_would_swallow() {
        for segment in ["", ".", ".."] {
            assert!(url(&["project", segment], &[]).is_none(), "{segment:?}");
        }
    }

    #[test]
    fn a_query_value_is_encoded() {
        let search = ModSearch::new("a&b=c #", target(), SortOrder::Relevance);

        let address = search_url(&search).unwrap();

        let pairs: Vec<(String, String)> = address
            .query_pairs()
            .map(|(name, value)| (name.into_owned(), value.into_owned()))
            .collect();
        assert_eq!(pairs[0], ("query".to_owned(), "a&b=c #".to_owned()));
        assert_eq!(
            pairs[1].1,
            r#"[["project_type:mod"],["versions:1.20.1"],["categories:fabric"]]"#
        );
        assert_eq!(address.host_str(), Some("api.modrinth.com"));
    }

    #[test]
    fn lists_are_json_arrays() {
        assert_eq!(json_list(["a", "b\"c"]), r#"["a","b\"c"]"#);
        assert_eq!(json_list([]), "[]");
    }

    #[test]
    fn the_versions_address_filters_on_the_server_and_skips_changelogs() {
        let address = project_versions_url("sodium", &target()).unwrap();

        let query: Vec<_> = address
            .query_pairs()
            .map(|(n, v)| format!("{n}={v}"))
            .collect();
        assert_eq!(address.path(), "/v2/project/sodium/version");
        assert_eq!(
            query,
            [
                r#"game_versions=["1.20.1"]"#,
                r#"loaders=["fabric"]"#,
                "include_changelog=false"
            ]
        );
    }
}
