//! An element of a rendered phpDocumentor page, with the selection and text reads the page readers
//! use. Every page reader in this language goes through this one wrapper.

use scraper::{ElementRef, Selector};

/// An element of a rendered page. The selectors are constants of the page readers, so a bad one is
/// a programming error and panics.
#[derive(Clone, Copy)]
pub(crate) struct Element<'a>(ElementRef<'a>);

impl<'a> Element<'a> {
    /// Wraps a node of the parsed page.
    pub(crate) fn new(node: ElementRef<'a>) -> Self {
        Self(node)
    }

    /// The underlying node, for the readers that walk its children.
    pub(crate) fn node(&self) -> ElementRef<'a> {
        self.0
    }

    /// The tag name of the element, such as `article` or `div`.
    pub(crate) fn tag(&self) -> &str {
        self.0.value().name()
    }

    /// Every descendant matching the CSS selector, in document order.
    pub(crate) fn all(&self, css: &str) -> Vec<Element<'a>> {
        let selector = Selector::parse(css).expect("static selector");
        self.0.select(&selector).map(Element).collect()
    }

    /// The first descendant matching the CSS selector.
    pub(crate) fn first(&self, css: &str) -> Option<Element<'a>> {
        let selector = Selector::parse(css).expect("static selector");
        self.0.select(&selector).next().map(Element)
    }

    /// Whether the element carries the given class token.
    pub(crate) fn has_class(&self, token: &str) -> bool {
        self.0
            .value()
            .attr("class")
            .unwrap_or("")
            .split_whitespace()
            .any(|c| c == token)
    }

    /// The text with every whitespace run collapsed to one space.
    pub(crate) fn text(&self) -> String {
        self.0
            .text()
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The text exactly as the page holds it, with its whitespace.
    pub(crate) fn raw_text(&self) -> String {
        self.0.text().collect()
    }

    /// The value of an attribute, when the element has it.
    pub(crate) fn attr(&self, name: &str) -> Option<&'a str> {
        self.0.value().attr(name)
    }
}
