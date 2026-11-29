//! The `dart doc` page helpers: the element selectors and the text of a page element.

use super::super::json::norm;
use scraper::{ElementRef, Selector};

pub(super) fn sel(s: &str) -> Selector {
    Selector::parse(s).expect("static selector")
}

pub(super) fn has_class(e: &ElementRef, c: &str) -> bool {
    e.value()
        .attr("class")
        .is_some_and(|v| v.split_whitespace().any(|x| x == c))
}

pub(super) fn text(e: ElementRef) -> String {
    norm(&e.text().collect::<String>())
}
