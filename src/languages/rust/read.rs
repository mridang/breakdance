//! Text reads of rustdoc elements. The element is the shared `Node`; these reads add what is
//! specific to rustdoc's markup: which descendants a text leaves out, the where-clause, the
//! docstring that follows a member, and the deprecation badge.

use super::signature::deprecation;
use crate::base::html::{Node, collapse_whitespace};
use crate::model::Deprecation;
use scraper::ElementRef;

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
    /// True when the descendant is left out of the text.
    fn skips(self, n: Node<'_>) -> bool {
        match self {
            Self::Nothing => false,
            Self::Where => n.has_class("where"),
            Self::Chrome => {
                ["where", "comment", "anchor", "rightside", "src", "since"]
                    .iter()
                    .any(|c| n.has_class(c))
                    || n.tag() == "button"
            }
        }
    }
}

/// The text under the element, with the skipped descendants left out. Not normalised.
pub(crate) fn raw_text_of(node: Node<'_>, skip: Skip) -> String {
    node.0
        .children()
        .map(|child| match child.value().as_text() {
            Some(text) => text.to_string(),
            None => ElementRef::wrap(child)
                .map(Node)
                .filter(|c| !skip.skips(*c))
                .map(|c| raw_text_of(c, skip))
                .unwrap_or_default(),
        })
        .collect()
}

/// The text under the element, whitespace collapsed, with the skipped descendants left out.
pub(crate) fn text_of(node: Node<'_>, skip: Skip) -> String {
    collapse_whitespace(&raw_text_of(node, skip))
}

/// The where-clause under the element, normalised; empty when it has none.
pub(crate) fn where_of(node: Node<'_>) -> String {
    node.first(WHERE)
        .map(|w| text_of(w, Skip::Nothing))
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
        .then(|| text_of(next, Skip::Nothing))
}

/// The deprecation badge under the element, if it carries one.
pub(crate) fn deprecated_of(node: Node<'_>) -> Option<Deprecation> {
    node.first(DEPRECATED)
        .map(|d| deprecation(&text_of(d, Skip::Nothing)))
}

/// True when the element sits inside a member section, not the page's main section.
pub(crate) fn in_member(node: Node<'_>) -> bool {
    node.ancestors()
        .into_iter()
        .any(|a| a.tag() == "section" && a.attr("id") != Some("main-content"))
}
