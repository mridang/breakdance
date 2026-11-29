//! Selector and text helpers for the phpDocumentor HTML reader.

use scraper::{ElementRef, Selector};

/// Parses a CSS selector that is known to be valid.
pub(crate) fn sel(s: &str) -> Selector {
    Selector::parse(s).expect("static selector")
}

/// The class tokens of an element, in the order the page gives them.
pub(crate) fn classes(e: &ElementRef) -> Vec<String> {
    e.value()
        .attr("class")
        .unwrap_or("")
        .split_whitespace()
        .map(str::to_string)
        .collect()
}

/// Whether an element carries the given class token.
pub(crate) fn has(e: &ElementRef, token: &str) -> bool {
    classes(e).iter().any(|c| c == token)
}

/// The text of an element with every whitespace run collapsed to one space.
pub(crate) fn norm_text(e: ElementRef) -> String {
    e.text()
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
