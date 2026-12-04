//! An element of a DocFX page, with the reads the page readers need: scoped descendant queries,
//! attributes, class checks and whitespace-collapsed text. This is the only element wrapper the
//! .NET readers use, so it is the one place to swap for a shared core.

use scraper::{ElementRef, Selector};

/// One element of a DocFX page. Every query is scoped to the element.
#[derive(Clone, Copy)]
pub(crate) struct Element<'a>(pub(crate) ElementRef<'a>);

impl<'a> Element<'a> {
    /// Every descendant matching `css`, in document order.
    pub(crate) fn all(self, css: &str) -> Vec<Element<'a>> {
        self.0.select(&selector(css)).map(Element).collect()
    }

    /// The first descendant matching `css`.
    pub(crate) fn first(self, css: &str) -> Option<Element<'a>> {
        self.0.select(&selector(css)).next().map(Element)
    }

    /// The tag name of the element.
    pub(crate) fn tag(self) -> &'a str {
        self.0.value().name()
    }

    /// The value of an attribute, when the element has it.
    pub(crate) fn attr(self, name: &str) -> Option<&'a str> {
        self.0.value().attr(name)
    }

    /// Whether the element's class attribute names `class`.
    pub(crate) fn has_class(self, class: &str) -> bool {
        self.attr("class")
            .is_some_and(|value| value.split_whitespace().any(|name| name == class))
    }

    /// The text of the element with every run of whitespace collapsed to one space.
    pub(crate) fn text(self) -> String {
        collapse(&self.0.text().collect::<String>())
    }

    /// The text of the element, trimmed at both ends and otherwise kept as written.
    pub(crate) fn raw_text(self) -> String {
        self.0.text().collect::<String>().trim().to_string()
    }
}

/// Parses a static CSS selector. The selectors are fixed in the readers, so a bad one is a bug.
pub(crate) fn selector(css: &str) -> Selector {
    Selector::parse(css).expect("static selector")
}

/// Collapses every run of whitespace to one space and trims both ends.
fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
