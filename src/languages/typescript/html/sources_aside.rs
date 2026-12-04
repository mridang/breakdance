//! A `aside.tsd-sources` block: the source location and the relation notes of a declaration.

use super::element::Element;
use super::relation::RelationNote;
use crate::model::Location;

/// The sources aside of a declaration or member: `Defined in index.ts:9` and relation notes.
pub(crate) struct SourcesAside<'a>(Element<'a>);

impl<'a> SourcesAside<'a> {
    pub(crate) fn new(aside: Element<'a>) -> Self {
        Self(aside)
    }

    /// `Defined in index.ts:9` from the items of the aside's lists.
    pub(crate) fn location(&self) -> Option<Location> {
        self.0
            .children_named("ul")
            .into_iter()
            .flat_map(|ul| ul.children_named("li"))
            .find_map(|li| {
                let text = li.text();
                let rest = text.strip_prefix("Defined in ")?;
                let (file, line) = rest.rsplit_once(':')?;
                Some(Location {
                    file: file.trim().replace('\\', "/"),
                    line: line.trim().parse().ok()?,
                })
            })
    }

    /// The relation notes the aside's paragraphs state.
    pub(crate) fn relations(&self) -> Vec<RelationNote> {
        self.0
            .children_named("p")
            .into_iter()
            .filter_map(|p| RelationNote::parse(&p.text()))
            .collect()
    }
}
