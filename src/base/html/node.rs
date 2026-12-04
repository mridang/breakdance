//! A rendered element as the readers see it: selection, attributes, text and the links it holds.

use super::text::{collapse_whitespace, has_class};
use scraper::{ElementRef, Selector};

/// An element of a rendered page, with the queries the readers run on it. Copies are cheap.
#[derive(Clone, Copy)]
pub struct Node<'a>(pub ElementRef<'a>);

/// A child of an element, in document order: a run of text as written, or a child element.
#[derive(Clone, Copy)]
pub enum Child<'a> {
    /// A run of text directly under the parent, unchanged.
    Text(&'a str),
    /// A child element.
    Element(Node<'a>),
}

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

    /// The direct children in document order: each run of text as written, and each child element.
    pub fn nodes(self) -> Vec<Child<'a>> {
        self.0
            .children()
            .filter_map(|child| match ElementRef::wrap(child) {
                Some(el) => Some(Child::Element(Node(el))),
                None => child.value().as_text().map(|t| Child::Text(&t[..])),
            })
            .collect()
    }

    /// The first direct child element matching the CSS selector. Deeper descendants are not searched.
    pub fn child(self, css: &str) -> Option<Node<'a>> {
        let selector = parse(css);
        self.0
            .children()
            .filter_map(ElementRef::wrap)
            .find(|el| selector.matches(el))
            .map(Node)
    }

    /// Every direct child element matching the CSS selector, in order. Deeper descendants are not
    /// searched.
    pub fn children_matching(self, css: &str) -> Vec<Node<'a>> {
        let selector = parse(css);
        self.0
            .children()
            .filter_map(ElementRef::wrap)
            .filter(|el| selector.matches(el))
            .map(Node)
            .collect()
    }

    /// Whether the element's class attribute holds a class name that starts with `prefix`.
    pub fn has_class_prefix(self, prefix: &str) -> bool {
        self.0
            .value()
            .classes()
            .any(|name| name.starts_with(prefix))
    }

    /// Whether some ancestor of the element matches the CSS selector. The element itself is not
    /// checked.
    pub fn within(self, css: &str) -> bool {
        let selector = parse(css);
        self.ancestors()
            .into_iter()
            .any(|ancestor| selector.matches(&ancestor.0))
    }

    /// All the text under the element as written: every descendant's text joined, with no
    /// whitespace collapsed.
    pub fn raw_text(self) -> String {
        self.0.text().collect()
    }

    /// The text under the element with whitespace collapsed, leaving out the text of every
    /// descendant that matches one of the CSS selectors in `skip`.
    pub fn text_without(self, skip: &[&str]) -> String {
        collapse_whitespace(&self.raw_text_without(skip))
    }

    /// The text under the element as written, leaving out the text of every descendant that matches
    /// one of the CSS selectors in `skip`. Whitespace is not collapsed.
    pub fn raw_text_without(self, skip: &[&str]) -> String {
        let selectors: Vec<Selector> = skip.iter().map(|css| parse(css)).collect();
        self.kept_text(&selectors)
    }

    /// The text under the element, skipping each descendant that one of the selectors matches.
    fn kept_text(self, skip: &[Selector]) -> String {
        self.0
            .children()
            .map(|child| match ElementRef::wrap(child) {
                Some(el) if skip.iter().any(|selector| selector.matches(&el)) => String::new(),
                Some(el) => Node(el).kept_text(skip),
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
