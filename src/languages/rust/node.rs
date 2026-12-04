//! A rendered element as the Rust readers see it: selection, attributes, position and the text
//! under it. This is the one place the readers wrap an element.

use super::signature::deprecation;
use crate::base::html::{collapse_whitespace, has_class};
use crate::model::Deprecation;
use scraper::{ElementRef, Selector};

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
            Self::Where => n.has("where"),
            Self::Chrome => {
                ["where", "comment", "anchor", "rightside", "src", "since"]
                    .iter()
                    .any(|c| n.has(c))
                    || n.tag() == "button"
            }
        }
    }
}

/// One element of a rustdoc page.
#[derive(Clone, Copy)]
pub(crate) struct Node<'a>(pub(crate) ElementRef<'a>);

impl<'a> Node<'a> {
    /// Wraps an element of the page.
    pub(crate) fn wrap(element: ElementRef<'a>) -> Self {
        Self(element)
    }

    /// The descendants that match the selector, in document order.
    pub(crate) fn select(self, css: &str) -> Vec<Node<'a>> {
        let selector = Selector::parse(css).expect("static selector");
        self.0.select(&selector).map(Node).collect()
    }

    /// The first descendant that matches the selector.
    pub(crate) fn first(self, css: &str) -> Option<Node<'a>> {
        self.select(css).into_iter().next()
    }

    /// The element's tag name.
    pub(crate) fn tag(self) -> &'a str {
        self.0.value().name()
    }

    /// True when the element carries the class.
    pub(crate) fn has(self, class: &str) -> bool {
        has_class(&self.0, class)
    }

    /// The attribute's value, or none when the element does not carry it.
    pub(crate) fn attr_opt(self, name: &str) -> Option<&'a str> {
        self.0.value().attr(name)
    }

    /// The attribute's value, or an empty string when the element does not carry it.
    pub(crate) fn attr(self, name: &str) -> String {
        self.attr_opt(name).unwrap_or("").to_string()
    }

    /// The element's parent element, if it has one.
    pub(crate) fn parent(self) -> Option<Node<'a>> {
        self.0.parent().and_then(ElementRef::wrap).map(Node)
    }

    /// The element's ancestors, nearest first.
    pub(crate) fn ancestors(self) -> impl Iterator<Item = Node<'a>> {
        self.0.ancestors().filter_map(ElementRef::wrap).map(Node)
    }

    /// The element siblings that follow this one.
    pub(crate) fn following(self) -> impl Iterator<Item = Node<'a>> {
        self.0
            .next_siblings()
            .filter_map(ElementRef::wrap)
            .map(Node)
    }

    /// True when the element sits inside a member section, not the page's main section.
    pub(crate) fn in_member(self) -> bool {
        self.ancestors()
            .any(|a| a.tag() == "section" && a.attr_opt("id") != Some("main-content"))
    }

    /// The text under the element, with the skipped descendants left out. Not normalised.
    pub(crate) fn raw_text(self, skip: Skip) -> String {
        self.0
            .children()
            .map(|child| match child.value().as_text() {
                Some(text) => text.to_string(),
                None => ElementRef::wrap(child)
                    .map(Node)
                    .filter(|c| !skip.skips(*c))
                    .map(|c| c.raw_text(skip))
                    .unwrap_or_default(),
            })
            .collect()
    }

    /// The text under the element, whitespace collapsed.
    pub(crate) fn text(self, skip: Skip) -> String {
        collapse_whitespace(&self.raw_text(skip))
    }

    /// The where-clause under this element, normalised; empty when it has none.
    pub(crate) fn where_clause(self) -> String {
        self.first(".where")
            .map(|w| w.text(Skip::Nothing))
            .unwrap_or_default()
    }

    /// The docstring that follows a member. A member inside a `summary` has its docstring after
    /// that summary, so the search starts there.
    pub(crate) fn docblock(self) -> Option<String> {
        let anchor = match self.parent() {
            Some(p) if p.tag() == "summary" => p,
            _ => self,
        };
        let next = anchor.following().next()?;
        next.has("docblock").then(|| next.text(Skip::Nothing))
    }

    /// The deprecation badge under this element, if it carries one.
    pub(crate) fn deprecated(self) -> Option<Deprecation> {
        self.first(".stab.deprecated")
            .map(|d| deprecation(&d.text(Skip::Nothing)))
    }
}
