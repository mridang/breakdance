//! A rendered element as the Rust readers see it: selection, attributes and position.

use crate::base::html::has_class;
use scraper::{ElementRef, Selector};

pub(crate) use super::skip::Skip;

/// One element of a rustdoc page.
#[derive(Clone, Copy)]
pub(crate) struct Node<'a>(pub(super) ElementRef<'a>);

impl<'a> Node<'a> {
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

    pub(crate) fn tag(self) -> &'a str {
        self.0.value().name()
    }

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

    pub(crate) fn parent(self) -> Option<Node<'a>> {
        self.0.parent().and_then(ElementRef::wrap).map(Node)
    }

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
}
