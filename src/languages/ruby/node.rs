//! One element of a YARD page, with the reads the page readers need: selecting descendants, the
//! children as text runs and elements, attributes, collapsed and raw text, and the text that skips
//! marked subtrees. This is the only file that wraps a scraper element.

use crate::base::html::{Source, collapse_whitespace, has_class};
use scraper::{ElementRef, Node, Selector};
use std::iter::once;

/// One element of a rendered page, as the page readers read it.
#[derive(Clone, Copy)]
pub(crate) struct Element<'a>(ElementRef<'a>);

/// One child of an element: a run of text, as written, or another element. Comments and other nodes
/// are not children the readers see.
pub(crate) enum Child<'a> {
    /// A run of text.
    Text(&'a str),
    /// An element.
    Element(Element<'a>),
}

impl<'a> Element<'a> {
    /// Wraps a scraper element.
    pub(crate) fn new(node: ElementRef<'a>) -> Self {
        Self(node)
    }

    /// Every descendant that matches the CSS selector, in document order.
    pub(crate) fn all(self, css: &str) -> Vec<Element<'a>> {
        self.0.select(&selector(css)).map(Element).collect()
    }

    /// The first descendant that matches the CSS selector.
    pub(crate) fn first(self, css: &str) -> Option<Element<'a>> {
        self.0.select(&selector(css)).next().map(Element)
    }

    /// The element children, in document order.
    pub(crate) fn children(self) -> Vec<Element<'a>> {
        self.0
            .children()
            .filter_map(ElementRef::wrap)
            .map(Element)
            .collect()
    }

    /// The text and element children, in document order.
    pub(crate) fn content(self) -> Vec<Child<'a>> {
        self.0
            .children()
            .filter_map(|node| match node.value() {
                Node::Text(text) => Some(Child::Text(text)),
                Node::Element(_) => ElementRef::wrap(node).map(|e| Child::Element(Element(e))),
                _ => None,
            })
            .collect()
    }

    /// The first element child that has the class.
    pub(crate) fn child(self, class: &str) -> Option<Element<'a>> {
        self.children().into_iter().find(|c| c.has_class(class))
    }

    /// The parent element, if there is one.
    pub(crate) fn parent(self) -> Option<Element<'a>> {
        self.0.parent().and_then(ElementRef::wrap).map(Element)
    }

    /// True when the element's class attribute holds the class.
    pub(crate) fn has_class(self, class: &str) -> bool {
        has_class(&self.0, class)
    }

    /// The element's tag name.
    pub(crate) fn tag(self) -> &'a str {
        self.0.value().name()
    }

    /// The value of an attribute, when the element has it.
    pub(crate) fn attr(self, name: &str) -> Option<&'a str> {
        self.0.value().attr(name)
    }

    /// The text, with runs of whitespace collapsed to one space.
    pub(crate) fn text(self) -> String {
        Source::Text.read(self.0)
    }

    /// The text as written, without collapsing whitespace.
    pub(crate) fn raw_text(self) -> String {
        self.0.text().collect()
    }

    /// Each run of text inside the element, in document order.
    pub(crate) fn text_pieces(self) -> Vec<&'a str> {
        self.0.text().collect()
    }

    /// The text, leaving out the subtrees of elements with one of the `skip` classes.
    pub(crate) fn text_skipping(self, skip: &[&str]) -> String {
        collapse_whitespace(&self.raw_skipping(skip))
    }

    /// The text as written, leaving out the subtrees of elements with one of the `skip` classes.
    fn raw_skipping(self, skip: &[&str]) -> String {
        self.content()
            .into_iter()
            .map(|child| match child {
                Child::Text(text) => text.to_string(),
                Child::Element(el) if !skip.iter().any(|s| el.has_class(s)) => {
                    el.raw_skipping(skip)
                }
                Child::Element(_) => String::new(),
            })
            .collect()
    }
}

/// The list with `item` added at its end.
pub(crate) fn appended<T>(list: Vec<T>, item: T) -> Vec<T> {
    list.into_iter().chain(once(item)).collect()
}

/// A selector from one of the static CSS strings the readers declare.
fn selector(css: &str) -> Selector {
    Selector::parse(css).expect("static selector")
}
