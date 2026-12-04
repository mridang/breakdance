//! One element of a YARD page. The page objects read children, classes, attributes and text
//! through this type, and name their CSS selectors as constants.

use crate::base::html::{Source, has_class};
use scraper::{ElementRef, Selector};

/// An element of a rendered page, as the page objects read it.
#[derive(Clone, Copy)]
pub(crate) struct Element<'a>(ElementRef<'a>);

impl<'a> Element<'a> {
    /// Wraps a scraper element.
    pub(crate) fn new(node: ElementRef<'a>) -> Self {
        Self(node)
    }

    /// The wrapped scraper element, for the child readers.
    pub(super) fn node(&self) -> ElementRef<'a> {
        self.0
    }

    /// Every descendant that matches the CSS selector, in document order.
    pub(crate) fn all(&self, css: &str) -> Vec<Element<'a>> {
        self.0.select(&selector(css)).map(Element).collect()
    }

    /// The first descendant that matches the CSS selector.
    pub(crate) fn first(&self, css: &str) -> Option<Element<'a>> {
        self.0.select(&selector(css)).next().map(Element)
    }

    /// The element children, in document order.
    pub(crate) fn children(&self) -> Vec<Element<'a>> {
        self.0
            .children()
            .filter_map(ElementRef::wrap)
            .map(Element)
            .collect()
    }

    /// The first element child that has the class.
    pub(crate) fn child(&self, class: &str) -> Option<Element<'a>> {
        self.children().into_iter().find(|c| c.has_class(class))
    }

    /// The parent element, if there is one.
    pub(crate) fn parent(&self) -> Option<Element<'a>> {
        self.0.parent().and_then(ElementRef::wrap).map(Element)
    }

    /// True when the element's class attribute holds the class.
    pub(crate) fn has_class(&self, class: &str) -> bool {
        has_class(&self.0, class)
    }

    /// The element's tag name.
    pub(crate) fn tag(&self) -> &'a str {
        self.0.value().name()
    }

    /// The value of an attribute, when the element has it.
    pub(crate) fn attr(&self, name: &str) -> Option<&'a str> {
        self.0.value().attr(name)
    }

    /// The text, with runs of whitespace collapsed to one space.
    pub(crate) fn text(&self) -> String {
        Source::Text.read(self.0)
    }

    /// The text as written, without collapsing whitespace.
    pub(crate) fn raw_text(&self) -> String {
        self.0.text().collect()
    }

    /// Each run of text inside the element, in document order.
    pub(crate) fn text_pieces(&self) -> Vec<&'a str> {
        self.0.text().collect()
    }
}

/// Compiles a CSS selector. The page objects pass constants, which are always valid.
fn selector(css: &str) -> Selector {
    Selector::parse(css).expect("static selector")
}
