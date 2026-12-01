//! Searching for mods: what the player asks and how a page of results looks.

use super::project::{ModProject, ModTarget};

/// Most results one page can hold.
pub const MAX_PAGE_SIZE: u32 = 50;
/// Results of a page when the caller does not say.
pub const DEFAULT_PAGE_SIZE: u32 = 20;
/// Longest search text sent to the source, in characters. It is what the player typed, and
/// the only thing of theirs that ever leaves the computer for a search.
pub const MAX_QUERY_CHARS: usize = 100;

/// How results are ordered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SortOrder {
    /// The best match of the text first.
    Relevance,
    /// The most downloaded first.
    Downloads,
    /// The most followed first.
    Follows,
    /// The most recently published first.
    Newest,
    /// The most recently updated first.
    Updated,
}

/// A search for mods that work with an instance.
///
/// Built with [`ModSearch::new`], which trims the text and keeps the page inside the limits,
/// so whatever the interface sends, the request to the source stays small.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ModSearch {
    /// Words to look for. May be empty: then the source lists its best mods.
    pub text: String,
    /// The Minecraft version and loader the mods must work with.
    pub target: ModTarget,
    /// The order of the results.
    pub order: SortOrder,
    /// How many results to skip: the page starts here.
    pub offset: u32,
    /// How many results to return, at most [`MAX_PAGE_SIZE`].
    pub limit: u32,
}

impl ModSearch {
    /// A search for `text` on `target`, the first [`DEFAULT_PAGE_SIZE`] results. Surrounding
    /// whitespace is trimmed and the text is cut to [`MAX_QUERY_CHARS`] characters.
    #[must_use]
    pub fn new(text: &str, target: ModTarget, order: SortOrder) -> Self {
        Self {
            text: text.trim().chars().take(MAX_QUERY_CHARS).collect(),
            target,
            order,
            offset: 0,
            limit: DEFAULT_PAGE_SIZE,
        }
    }

    /// The same search for another page: `limit` is kept between 1 and [`MAX_PAGE_SIZE`].
    #[must_use]
    pub fn page(self, offset: u32, limit: u32) -> Self {
        Self {
            offset,
            limit: limit.clamp(1, MAX_PAGE_SIZE),
            ..self
        }
    }
}

/// One page of results.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ModSearchPage {
    /// The mods of this page.
    pub hits: Vec<ModProject>,
    /// How many mods match in total, across every page.
    pub total: u64,
    /// Where this page starts.
    pub offset: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loader::LoaderKind;
    use crate::version::VersionId;

    fn target() -> ModTarget {
        ModTarget::new(VersionId::parse("1.20.1").unwrap(), LoaderKind::Fabric).unwrap()
    }

    #[test]
    fn trims_the_text_and_cuts_it_to_the_limit() {
        let long = "x".repeat(MAX_QUERY_CHARS + 50);

        let search = ModSearch::new(&format!("  {long}  "), target(), SortOrder::Relevance);

        assert_eq!(search.text.chars().count(), MAX_QUERY_CHARS);
        assert_eq!(
            ModSearch::new("  map ", target(), SortOrder::Relevance)
                .page(0, 20)
                .text,
            "map"
        );
    }

    #[test]
    fn cuts_by_characters_not_bytes() {
        let accents = "é".repeat(MAX_QUERY_CHARS + 1);

        let search = ModSearch::new(&accents, target(), SortOrder::Relevance).page(0, 20);

        assert_eq!(search.text.chars().count(), MAX_QUERY_CHARS);
    }

    #[test]
    fn keeps_the_page_size_between_one_and_the_maximum() {
        let size = |limit| {
            ModSearch::new("", target(), SortOrder::Downloads)
                .page(0, limit)
                .limit
        };

        assert_eq!(size(0), 1);
        assert_eq!(size(20), 20);
        assert_eq!(size(10_000), MAX_PAGE_SIZE);
    }
}
