//! The element a page object wraps, with the selection, attribute and text reads they share.

use crate::base::html::{Source, has_class};
use scraper::{ElementRef, Selector};

/// An element of a javadoc page. Page objects wrap one and read their parts through it.
#[derive(Clone, Copy)]
pub(crate) struct Node<'a>(ElementRef<'a>);

impl<'a> Node<'a> {
    pub(crate) fn new(element: ElementRef<'a>) -> Self {
        Self(element)
    }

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
        let elements = self.0.children().filter_map(ElementRef::wrap);
        elements.map(Node).collect()
    }

    /// The element itself, for walking its descendants as the HTML tree has them.
    pub(crate) fn element(self) -> ElementRef<'a> {
        self.0
    }

    /// The tag name of the element.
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

    /// The whitespace-collapsed text of the element.
    pub(crate) fn text(self) -> String {
        Source::Text.read(self.0)
    }

    /// The element's text with each type link replaced by its qualified name.
    pub(crate) fn qualified_text(self) -> String {
        let mut out = String::new();
        for child in self.0.children() {
            if let Some(text) = child.value().as_text() {
                out.push_str(text);
            } else if let Some(el) = ElementRef::wrap(child) {
                if el.value().name() == "a" {
                    out.push_str(&Node(el).link_name());
                } else {
                    out.push_str(&Node(el).qualified_text());
                }
            }
        }
        out
    }

    /// The qualified name a link stands for, from its `title` and the file it points at. Anchors
    /// and unknown links keep their text.
    fn link_name(self) -> String {
        let shown = self.text();
        let href = self.attr("href").unwrap_or("");
        let title = self.attr("title").unwrap_or("");
        if href.is_empty() || href.contains('#') {
            return shown;
        }
        let file = href.rsplit('/').next().unwrap_or(href);
        let Some(stem) = file.strip_suffix(".html") else {
            return shown;
        };
        let at = if shown.starts_with('@') { "@" } else { "" };
        match title.rsplit_once(" in ").map(|(_, p)| p.trim()) {
            Some(pkg) if !pkg.is_empty() => format!("{at}{pkg}.{stem}"),
            _ => shown,
        }
    }
}

/// A selector from a static string the page objects declare.
fn selector(css: &str) -> Selector {
    Selector::parse(css).expect("static selector")
}
