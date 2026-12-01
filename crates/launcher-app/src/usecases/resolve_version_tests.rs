use launcher_domain::version::details::JavaRequirement;

use super::*;
use crate::testing::InMemoryVersionSource;

fn id(raw: &str) -> VersionId {
    VersionId::parse(raw).unwrap()
}

fn details(raw_id: &str, parent: Option<&str>, main_class: Option<&str>) -> VersionDetails {
    VersionDetails {
        id: id(raw_id),
        inherits_from: parent.map(id),
        main_class: main_class.map(str::to_owned),
        java: None,
        client: None,
        client_owner: None,
        asset_index: None,
        logging: None,
        libraries: Vec::new(),
        arguments: None,
    }
}

fn resolver(versions: Vec<VersionDetails>) -> ResolveVersion<InMemoryVersionSource> {
    ResolveVersion::new(InMemoryVersionSource::with_versions(versions))
}

#[tokio::test]
async fn resolves_a_version_without_parent() {
    let use_case = resolver(vec![details("1.7.10", None, Some("Main"))]);

    let resolved = use_case.execute(&id("1.7.10")).await.unwrap();

    assert_eq!(resolved.main_class, "Main");
    assert_eq!(resolved.java, JavaRequirement::legacy());
}

#[tokio::test]
async fn merges_a_chain_of_three_from_the_root() {
    let mut root = details("base", None, Some("Root"));
    root.java = Some(JavaRequirement {
        component: "java-runtime-delta".to_owned(),
        major_version: 21,
    });
    let use_case = resolver(vec![
        root,
        details("middle", Some("base"), Some("Middle")),
        details("leaf", Some("middle"), None),
    ]);

    let resolved = use_case.execute(&id("leaf")).await.unwrap();

    assert_eq!(resolved.id, id("leaf"));
    assert_eq!(resolved.main_class, "Middle");
    assert_eq!(resolved.java.major_version, 21);
}

#[tokio::test]
async fn reports_a_missing_parent() {
    let use_case = resolver(vec![details("loader", Some("1.20.1"), Some("Knot"))]);

    let result = use_case.execute(&id("loader")).await;

    assert_eq!(
        result,
        Err(ResolveError::Source(VersionSourceError::NotFound {
            id: id("1.20.1")
        }))
    );
}

#[tokio::test]
async fn detects_inheritance_cycles() {
    let use_case = resolver(vec![
        details("a", Some("b"), Some("A")),
        details("b", Some("a"), Some("B")),
    ]);

    assert_eq!(
        use_case.execute(&id("a")).await,
        Err(ResolveError::InheritanceCycle)
    );
}

#[tokio::test]
async fn detects_a_version_that_inherits_from_itself() {
    let use_case = resolver(vec![details("a", Some("a"), Some("A"))]);

    assert_eq!(
        use_case.execute(&id("a")).await,
        Err(ResolveError::InheritanceCycle)
    );
}

#[tokio::test]
async fn stops_chains_that_are_too_long() {
    let versions = (0..=MAX_INHERITANCE_DEPTH).map(|level| {
        let parent = format!("v{}", level + 1);
        details(&format!("v{level}"), Some(&parent), Some("Main"))
    });
    let use_case = resolver(versions.collect());

    assert_eq!(
        use_case.execute(&id("v0")).await,
        Err(ResolveError::InheritanceTooDeep)
    );
}

#[tokio::test]
async fn accepts_a_chain_at_the_depth_limit() {
    let mut versions: Vec<VersionDetails> = (0..MAX_INHERITANCE_DEPTH - 1)
        .map(|level| {
            let parent = format!("v{}", level + 1);
            details(&format!("v{level}"), Some(&parent), None)
        })
        .collect();
    versions.push(details(
        &format!("v{}", MAX_INHERITANCE_DEPTH - 1),
        None,
        Some("Main"),
    ));

    assert!(resolver(versions).execute(&id("v0")).await.is_ok());
}

#[tokio::test]
async fn reports_a_chain_without_a_main_class() {
    let use_case = resolver(vec![details("1.0", None, None)]);

    assert_eq!(
        use_case.execute(&id("1.0")).await,
        Err(ResolveError::Incomplete(
            IncompleteVersion::MissingMainClass
        ))
    );
}

#[tokio::test]
async fn propagates_source_failures() {
    let use_case = ResolveVersion::new(InMemoryVersionSource::failing(
        VersionSourceError::HashMismatch,
    ));

    assert_eq!(
        use_case.execute(&id("1.0")).await,
        Err(ResolveError::Source(VersionSourceError::HashMismatch))
    );
}
