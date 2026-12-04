//! A node of a `dart doc` page: an element the page objects read, queried by CSS selector.

use crate::base::html::{collapse_whitespace, has_class};
use scraper::{ElementRef, Selector};

/// An element of a page. The page objects wrap one each and query it with their selectors.
#[derive(Clone, Copy)]
pub(crate) struct Node<'a>(ElementRef<'a>);

impl<'a> Node<'a> {
    /// Wraps an element of the page.
    pub(crate) fn wrap(element: ElementRef<'a>) -> Self {
        Self(element)
    }

    /// The element this node wraps.
    pub(crate) fn element(&self) -> ElementRef<'a> {
        self.0
    }

    /// Every descendant matching the CSS selector, in document order.
    pub(crate) fn select(&self, css: &str) -> Vec<Node<'a>> {
        let selector = parse(css);
        self.0.select(&selector).map(Node).collect()
    }

    /// The first descendant matching the CSS selector.
    pub(crate) fn first(&self, css: &str) -> Option<Node<'a>> {
        let selector = parse(css);
        self.0.select(&selector).next().map(Node)
    }

    /// The text of the node, with its whitespace collapsed.
    pub(crate) fn read(&self) -> String {
        collapse_whitespace(&self.text())
    }

    /// The text of the node, as the markup holds it.
    pub(crate) fn text(&self) -> String {
        self.0.text().collect()
    }

    /// The value of an attribute, when the element has it.
    pub(crate) fn attr(&self, name: &str) -> Option<&'a str> {
        self.0.value().attr(name)
    }

    /// Whether the element carries the class.
    pub(crate) fn has_class(&self, class: &str) -> bool {
        has_class(&self.0, class)
    }

    /// Whether an ancestor element carries the class.
    pub(crate) fn has_ancestor_class(&self, class: &str) -> bool {
        self.0
            .ancestors()
            .filter_map(ElementRef::wrap)
            .any(|a| has_class(&a, class))
    }

    /// The first following sibling element with the tag name, if any.
    pub(crate) fn next_sibling_named(&self, tag: &str) -> Option<Node<'a>> {
        self.0
            .next_siblings()
            .filter_map(ElementRef::wrap)
            .find(|s| s.value().name() == tag)
            .map(Node)
    }
}

/// Parses a selector that the readers name in their own consts; an invalid one is a bug.
fn parse(css: &str) -> Selector {
    Selector::parse(css).expect("static selector")
}
