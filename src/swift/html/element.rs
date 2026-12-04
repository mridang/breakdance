//! A rendered element, read through CSS selectors and text. The page objects reach the DOM only
//! through this type.

use crate::base::html::Source;
use scraper::node::Node as DomNode;
use scraper::{ElementRef, Selector};

/// An element of the rendered page.
#[derive(Clone, Copy)]
pub(super) struct Element<'a>(ElementRef<'a>);

/// One child of an element: a run of text, or a nested element.
pub(super) enum Child<'a> {
    Text(String),
    Element(Element<'a>),
}

impl<'a> Element<'a> {
    pub(super) fn new(element: ElementRef<'a>) -> Self {
        Self(element)
    }

    /// The descendants that match the selector, in document order.
    pub(super) fn all(self, css: &str) -> Vec<Element<'a>> {
        let selector = Selector::parse(css).expect("static selector");
        self.0.select(&selector).map(Element).collect()
    }

    /// The first descendant that matches the selector.
    pub(super) fn first(self, css: &str) -> Option<Element<'a>> {
        self.all(css).into_iter().next()
    }

    /// The element's text, with whitespace collapsed.
    pub(super) fn text(self) -> String {
        Source::Text.read(self.0)
    }

    /// The element's text exactly as the page wrote it.
    pub(super) fn raw_text(self) -> String {
        self.0.text().collect()
    }

    /// The value of an attribute, when the element has it.
    pub(super) fn attr(self, name: &str) -> Option<&'a str> {
        self.0.value().attr(name)
    }

    /// The element's class attribute, or an empty string.
    pub(super) fn class(self) -> &'a str {
        self.attr("class").unwrap_or("")
    }

    /// Whether the element sits inside an element with one of the given tag names.
    pub(super) fn is_inside(self, tags: &[&str]) -> bool {
        self.0
            .ancestors()
            .filter_map(ElementRef::wrap)
            .any(|a| tags.contains(&a.value().name()))
    }

    /// The text and element children, in document order.
    pub(super) fn children(self) -> Vec<Child<'a>> {
        self.0
            .children()
            .filter_map(|c| match c.value() {
                DomNode::Text(t) => Some(Child::Text(t.text.to_string())),
                DomNode::Element(_) => ElementRef::wrap(c).map(|e| Child::Element(Element(e))),
                _ => None,
            })
            .collect()
    }
}
