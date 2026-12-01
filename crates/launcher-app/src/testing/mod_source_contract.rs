//! Contract of [`ModSource`]: what every implementation must answer, the real ones and the
//! fake alike.

use launcher_domain::mods::search::{ModSearch, SortOrder};
use launcher_domain::mods::{ModTarget, ModVersionId, ProjectId};

use crate::ports::{ModSource, ModSourceError};

/// What a contract run needs to know about the implementation under test.
pub struct ModSourceSubject<S> {
    /// The implementation under test.
    pub source: S,
    /// The slug of a project the source has, with versions for [`Self::target`].
    pub known: ProjectId,
    /// A word that finds [`Self::known`] in a search for [`Self::target`].
    pub known_search: String,
    /// A project the source does not have.
    pub unknown: ProjectId,
    /// A version of [`Self::known`] that exists, or a made-up version if none is known.
    pub unknown_version: ModVersionId,
    /// A Minecraft version and loader [`Self::known`] has versions for.
    pub target: ModTarget,
    /// A target [`Self::known`] has no versions for.
    pub unsupported: ModTarget,
}

/// Runs every case of the [`ModSource`] contract.
///
/// # Panics
/// Panics, like any failing test, when the implementation breaks the contract.
pub async fn check_mod_source_contract<S: ModSource>(subject: ModSourceSubject<S>) {
    returns_a_project_by_slug_and_by_id(&subject).await;
    reports_a_missing_project(&subject).await;
    leaves_out_the_projects_it_does_not_have(&subject).await;
    lists_only_versions_that_work_with_the_target_and_can_be_verified(&subject).await;
    lists_no_versions_for_an_unsupported_target(&subject).await;
    returns_versions_by_id_and_leaves_out_unknown_ones(&subject).await;
    finds_the_project_when_searching_and_pages_the_results(&subject).await;
}

async fn returns_a_project_by_slug_and_by_id<S: ModSource>(subject: &ModSourceSubject<S>) {
    let by_slug = subject.source.project(&subject.known).await;
    let Ok(by_slug) = by_slug else {
        unreachable!("the known project must be found: {by_slug:?}")
    };
    assert_eq!(by_slug.slug, subject.known.as_str());
    assert!(!by_slug.title.is_empty(), "a project has a title");

    let by_id = subject.source.project(&by_slug.id).await;
    assert_eq!(by_id, Ok(by_slug));
}

async fn reports_a_missing_project<S: ModSource>(subject: &ModSourceSubject<S>) {
    let missing = subject.source.project(&subject.unknown).await;
    assert_eq!(missing, Err(ModSourceError::NotFound));

    let versions = subject
        .source
        .project_versions(&subject.unknown, &subject.target)
        .await;
    assert_eq!(versions, Err(ModSourceError::NotFound));
}

async fn leaves_out_the_projects_it_does_not_have<S: ModSource>(subject: &ModSourceSubject<S>) {
    let asked = [subject.unknown.clone(), subject.known.clone()];
    let found = subject.source.projects(&asked).await;
    let Ok(found) = found else {
        unreachable!("projects must be answered: {found:?}")
    };
    let slugs: Vec<&str> = found.iter().map(|project| project.slug.as_str()).collect();
    assert_eq!(slugs, [subject.known.as_str()]);
}

async fn lists_only_versions_that_work_with_the_target_and_can_be_verified<S: ModSource>(
    subject: &ModSourceSubject<S>,
) {
    let versions = subject
        .source
        .project_versions(&subject.known, &subject.target)
        .await;
    let Ok(versions) = versions else {
        unreachable!("the versions must be listed: {versions:?}")
    };
    assert!(!versions.is_empty(), "the known project has versions");
    let project = subject.source.project(&subject.known).await;
    let Ok(project) = project else {
        unreachable!("checked before")
    };
    for version in &versions {
        assert_eq!(version.project, project.id);
        assert!(version.is_compatible(&subject.target), "{}", version.id);
        let file = version.installable_file();
        let Some(file) = file else {
            unreachable!("{} has no installable file", version.id)
        };
        assert!(file.size > 0, "a file has a published size");
        assert!(file.url.starts_with("https://"), "{}", file.url);
    }
}

async fn lists_no_versions_for_an_unsupported_target<S: ModSource>(subject: &ModSourceSubject<S>) {
    let versions = subject
        .source
        .project_versions(&subject.known, &subject.unsupported)
        .await;
    assert_eq!(versions, Ok(Vec::new()));
}

async fn returns_versions_by_id_and_leaves_out_unknown_ones<S: ModSource>(
    subject: &ModSourceSubject<S>,
) {
    let listed = subject
        .source
        .project_versions(&subject.known, &subject.target)
        .await
        .unwrap_or_default();
    let Some(first) = listed.first() else {
        unreachable!("checked before")
    };
    let asked = [subject.unknown_version.clone(), first.id.clone()];

    let found = subject.source.versions(&asked).await;

    let Ok(found) = found else {
        unreachable!("versions must be answered: {found:?}")
    };
    assert_eq!(found.len(), 1);
    assert_eq!(&found[0], first);
}

async fn finds_the_project_when_searching_and_pages_the_results<S: ModSource>(
    subject: &ModSourceSubject<S>,
) {
    let search = ModSearch::new(
        &subject.known_search,
        subject.target.clone(),
        SortOrder::Relevance,
    )
    .page(0, 5);

    let page = subject.source.search(&search).await;

    let Ok(page) = page else {
        unreachable!("the search must be answered: {page:?}")
    };
    assert!(page.hits.len() <= 5, "a page never exceeds its limit");
    assert!(page.total >= page.hits.len() as u64);
    assert_eq!(page.offset, 0);
    assert!(
        page.hits
            .iter()
            .any(|hit| hit.slug == subject.known.as_str()),
        "the search finds the known project"
    );
}
