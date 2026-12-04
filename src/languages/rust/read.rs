//! Text reads of rustdoc elements. The element is the shared `Node`; these reads add what is
//! specific to rustdoc's markup: which descendants a text leaves out, the where-clause, the
//! docstring that follows a member, and the deprecation badge.

use super::signature::deprecation;
use crate::base::html::Node;
use crate::model::Deprecation;

/// The where-clause element of a declaration or heading.
const WHERE: &str = ".where";
/// The deprecation badge of an item or member.
const DEPRECATED: &str = ".stab.deprecated";
/// The class of a member's docstring block.
const DOCBLOCK: &str = "docblock";
/// The element a member's docstring follows when the member sits inside it.
const SUMMARY: &str = "summary";

/// What a text read leaves out of an element's text.
#[derive(Clone, Copy)]
pub(crate) enum Skip {
    /// Keep every descendant.
    Nothing,
    /// Leave out the `where` clauses.
    Where,
    /// Leave out rustdoc's page chrome: links, badges, source links and buttons.
    Chrome,
}

impl Skip {
    /// The selectors of the descendants this read leaves out.
    pub(crate) fn selectors(self) -> &'static [&'static str] {
        match self {
            Self::Nothing => &[],
            Self::Where => &[".where"],
            Self::Chrome => &[
                ".where",
                ".comment",
                ".anchor",
                ".rightside",
                ".src",
                ".since",
                "button",
            ],
        }
    }
}

/// The where-clause under the element, normalised; empty when it has none.
pub(crate) fn where_of(node: Node<'_>) -> String {
    node.first(WHERE)
        .map(|w| w.text_without(Skip::Nothing.selectors()))
        .unwrap_or_default()
}

/// The docstring that follows a member. A member inside a `summary` has its docstring after that
/// summary, so the search starts there.
pub(crate) fn docblock_of(node: Node<'_>) -> Option<String> {
    let anchor = match node.parent() {
        Some(p) if p.tag() == SUMMARY => p,
        _ => node,
    };
    let next = anchor.next_siblings().into_iter().next()?;
    next.has_class(DOCBLOCK)
        .then(|| next.text_without(Skip::Nothing.selectors()))
}

/// The deprecation badge under the element, if it carries one.
pub(crate) fn deprecated_of(node: Node<'_>) -> Option<Deprecation> {
    node.first(DEPRECATED)
        .map(|d| deprecation(&d.text_without(Skip::Nothing.selectors())))
}

/// True when the element sits inside a member section, not the page's main section.
pub(crate) fn in_member(node: Node<'_>) -> bool {
    node.ancestors()
        .into_iter()
        .any(|a| a.tag() == "section" && a.attr("id") != Some("main-content"))
}
