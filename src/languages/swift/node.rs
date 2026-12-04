//! An element of a rendered DocC page, read through CSS selectors and text. The page readers reach
//! the DOM only through this type.

use crate::base::html::Source;
use scraper::node::Node as DomNode;
use scraper::{ElementRef, Selector};

/// One element of a parsed page.
#[derive(Clone, Copy)]
pub(crate) struct Node<'a>(pub(crate) ElementRef<'a>);

/// One child of an element: a run of text exactly as written, or a nested element.
pub(crate) enum Child<'a> {
    /// A text run, as written in the page.
    Text(String),
    /// A nested element.
    Element(Node<'a>),
}

impl<'a> Node<'a> {
    /// The descendants that match the selector, in document order.
    pub(crate) fn all(self, css: &str) -> Vec<Node<'a>> {
        self.0.select(&selector(css)).map(Node).collect()
    }

    /// The first descendant that matches the selector.
    pub(crate) fn first(self, css: &str) -> Option<Node<'a>> {
        self.0.select(&selector(css)).next().map(Node)
    }

    /// The element's text, with runs of whitespace collapsed to one space.
    pub(crate) fn text(self) -> String {
        Source::Text.read(self.0)
    }

    /// The element's text exactly as the page wrote it.
    pub(crate) fn raw_text(self) -> String {
        self.0.text().collect()
    }

    /// The value of an attribute, when the element has it.
    pub(crate) fn attr(self, name: &str) -> Option<&'a str> {
        self.0.value().attr(name)
    }

    /// The element's class attribute, or an empty string.
    pub(crate) fn class(self) -> &'a str {
        self.attr("class").unwrap_or("")
    }

    /// Whether the element sits inside an element with one of the given tag names.
    pub(crate) fn is_inside(self, tags: &[&str]) -> bool {
        self.0
            .ancestors()
            .filter_map(ElementRef::wrap)
            .any(|a| tags.contains(&a.value().name()))
    }

    /// The text and element children, in document order.
    pub(crate) fn children(self) -> Vec<Child<'a>> {
        self.0
            .children()
            .filter_map(|c| match c.value() {
                DomNode::Text(t) => Some(Child::Text(t.text.to_string())),
                DomNode::Element(_) => ElementRef::wrap(c).map(|e| Child::Element(Node(e))),
                _ => None,
            })
            .collect()
    }
}

/// A selector from one of the static CSS strings the page readers declare.
fn selector(css: &str) -> Selector {
    Selector::parse(css).expect("static selector")
}
