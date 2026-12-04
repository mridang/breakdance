//! A rendered element as the readers see it: selection, attributes, text and the links it holds.

use super::text::{collapse_whitespace, has_class};
use scraper::{ElementRef, Selector};

/// An element of a rendered page, with the queries the readers run on it. Copies are cheap.
#[derive(Clone, Copy)]
pub struct Node<'a>(pub ElementRef<'a>);

/// How a language turns a link into a qualified name.
pub trait Links {
    /// The qualified name the link points at, or none when the language has no name for it.
    fn name(&self, link: Node<'_>) -> Option<String>;
}

impl<'a> Node<'a> {
    /// The first descendant matching the CSS selector, in document order.
    pub fn first(self, css: &str) -> Option<Node<'a>> {
        let selector = parse(css);
        self.0.select(&selector).next().map(Node)
    }

    /// Every descendant matching the CSS selector, in document order.
    pub fn all(self, css: &str) -> Vec<Node<'a>> {
        let selector = parse(css);
        self.0.select(&selector).map(Node).collect()
    }

    /// Whether any descendant matches the CSS selector.
    pub fn has(self, css: &str) -> bool {
        self.first(css).is_some()
    }

    /// The direct child elements, in order. Text and comments are left out.
    pub fn children(self) -> Vec<Node<'a>> {
        self.0
            .children()
            .filter_map(ElementRef::wrap)
            .map(Node)
            .collect()
    }

    /// The parent element, or none for the root of the page.
    pub fn parent(self) -> Option<Node<'a>> {
        self.0.parent().and_then(ElementRef::wrap).map(Node)
    }

    /// The ancestor elements, nearest first. The element itself is not one of them.
    pub fn ancestors(self) -> Vec<Node<'a>> {
        self.0
            .ancestors()
            .filter_map(ElementRef::wrap)
            .map(Node)
            .collect()
    }

    /// The sibling elements that follow this one, in order.
    pub fn next_siblings(self) -> Vec<Node<'a>> {
        self.0
            .next_siblings()
            .filter_map(ElementRef::wrap)
            .map(Node)
            .collect()
    }

    /// The element's tag name, such as `div`.
    pub fn tag(self) -> &'a str {
        self.0.value().name()
    }

    /// The value of an attribute, or none when the element does not carry it.
    pub fn attr(self, name: &str) -> Option<&'a str> {
        self.0.value().attr(name)
    }

    /// Whether the element's class attribute names `class`.
    pub fn has_class(self, class: &str) -> bool {
        has_class(&self.0, class)
    }

    /// All the text under the element, whitespace collapsed to single spaces and trimmed.
    pub fn text(self) -> String {
        collapse_whitespace(&self.0.text().collect::<String>())
    }

    /// The text of the element's direct text children only, whitespace collapsed. Text inside
    /// child elements is left out.
    pub fn own_text(self) -> String {
        let text: String = self
            .0
            .children()
            .filter_map(|child| child.value().as_text().map(|t| t.to_string()))
            .collect();
        collapse_whitespace(&text)
    }

    /// The text under the element with each link replaced by the name `links` gives it, or by its
    /// shown text when it has none. Whitespace is kept as written and nested elements are read the
    /// same way.
    pub fn linked_text(self, links: &impl Links) -> String {
        self.0
            .children()
            .map(|child| match ElementRef::wrap(child) {
                Some(el) => {
                    let node = Node(el);
                    let name = if node.tag() == "a" {
                        links.name(node)
                    } else {
                        None
                    };
                    name.unwrap_or_else(|| node.linked_text(links))
                }
                None => child
                    .value()
                    .as_text()
                    .map(|t| t.to_string())
                    .unwrap_or_default(),
            })
            .collect()
    }
}

/// Parses a selector that the readers name in their own consts; an invalid one is a bug.
pub(super) fn parse(css: &str) -> Selector {
    Selector::parse(css).expect("static selector")
}

#[cfg(test)]
#[path = "node.test.rs"]
mod tests;
