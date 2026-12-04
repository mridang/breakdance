//! An element of a javadoc page, with the reads both page kinds need: selecting descendants,
//! attributes, collapsed text, and text with each type link replaced by its qualified name.

use crate::base::html::{Source, has_class};
use scraper::{ElementRef, Node as DomNode, Selector};

/// One element of a parsed javadoc page.
#[derive(Clone, Copy)]
pub(crate) struct Node<'a>(pub(crate) ElementRef<'a>);

impl<'a> Node<'a> {
    /// The first descendant matching the selector.
    pub(crate) fn first(self, css: &str) -> Option<Node<'a>> {
        self.0.select(&selector(css)).next().map(Node)
    }

    /// Every descendant matching the selector, in document order.
    pub(crate) fn all(self, css: &str) -> Vec<Node<'a>> {
        self.0.select(&selector(css)).map(Node).collect()
    }

    /// The element children, in document order.
    pub(crate) fn children(self) -> Vec<Node<'a>> {
        self.0
            .children()
            .filter_map(ElementRef::wrap)
            .map(Node)
            .collect()
    }

    /// The tag name.
    pub(crate) fn tag(self) -> &'a str {
        self.0.value().name()
    }

    /// The value of an attribute, when the element has it.
    pub(crate) fn attr(self, name: &str) -> Option<&'a str> {
        self.0.value().attr(name)
    }

    /// Whether the element's class attribute contains the class.
    pub(crate) fn has_class(self, class: &str) -> bool {
        has_class(&self.0, class)
    }

    /// The text, with runs of whitespace collapsed to one space.
    pub(crate) fn text(self) -> String {
        Source::Text.read(self.0)
    }

    /// The text with each type link replaced by its qualified name, so `<a title="class in
    /// java.util" href="Map.html">Map</a>` reads as `java.util.Map`. Whitespace is kept as written.
    pub(crate) fn qualified_text(self) -> String {
        self.0
            .children()
            .map(|child| match child.value() {
                DomNode::Text(text) => text.to_string(),
                DomNode::Element(el) if el.name() == "a" => {
                    ElementRef::wrap(child).map_or_else(String::new, |a| Node(a).link_name())
                }
                DomNode::Element(_) => {
                    ElementRef::wrap(child).map_or_else(String::new, |e| Node(e).qualified_text())
                }
                _ => String::new(),
            })
            .collect()
    }

    /// The qualified name a link stands for, built from the package its `title` names and the file
    /// its `href` points at (`Map.Entry.html`). Anchors and links without a package keep their
    /// shown text.
    fn link_name(self) -> String {
        let shown = self.text();
        let href = self.attr("href").unwrap_or("");
        let package = self
            .attr("title")
            .and_then(|title| title.rsplit_once(" in "))
            .map(|(_, package)| package.trim())
            .filter(|package| !package.is_empty());
        let stem = href
            .rsplit('/')
            .next()
            .and_then(|file| file.strip_suffix(".html"))
            .filter(|_| !href.is_empty() && !href.contains('#'));
        let at = if shown.starts_with('@') { "@" } else { "" };
        match (stem, package) {
            (Some(stem), Some(package)) => format!("{at}{package}.{stem}"),
            _ => shown,
        }
    }
}

/// A selector from one of the static CSS strings the page readers declare.
fn selector(css: &str) -> Selector {
    Selector::parse(css).expect("static selector")
}
