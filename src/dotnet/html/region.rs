//! The element a page object reads. Queries are scoped to it; selectors are the page
//! object's associated consts.

use crate::base::html::Source;
use scraper::{ElementRef, Selector};

/// An element of a DocFX page, read through its descendant queries and text.
#[derive(Clone, Copy)]
pub(crate) struct Region<'a>(pub(crate) ElementRef<'a>);

impl<'a> Region<'a> {
    /// Every descendant matching `css`, in document order.
    pub(crate) fn all(self, css: &str) -> Vec<ElementRef<'a>> {
        self.0.select(&selector(css)).collect()
    }

    /// The first descendant matching `css`.
    pub(crate) fn first(self, css: &str) -> Option<ElementRef<'a>> {
        self.0.select(&selector(css)).next()
    }

    /// The element's text as the HTML source reads it.
    pub(crate) fn text(self) -> String {
        Source::Text.read(self.0)
    }

    /// The element's own text, trimmed.
    pub(crate) fn raw_text(self) -> String {
        self.0.text().collect::<String>().trim().to_string()
    }

    /// The value of an attribute, when present.
    pub(crate) fn attr(self, name: &str) -> Option<&'a str> {
        self.0.value().attr(name)
    }
}

fn selector(css: &str) -> Selector {
    Selector::parse(css).expect("static selector")
}
