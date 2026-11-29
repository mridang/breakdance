//! Small CSS and text helpers for reading YARD's HTML pages.

use crate::base::html::has_class;
use crate::ruby::text::norm;
use scraper::{ElementRef, Selector, node::Node};

/// Compiles a static CSS selector, which must be valid.
pub(crate) fn sel(s: &str) -> Selector {
    Selector::parse(s).expect("static selector")
}

/// The element children of `e`.
pub(crate) fn kids(e: ElementRef) -> Vec<ElementRef> {
    e.children().filter_map(ElementRef::wrap).collect()
}

/// The first element child of `e` with the class `class`.
pub(crate) fn kid<'a>(e: ElementRef<'a>, class: &str) -> Option<ElementRef<'a>> {
    kids(e).into_iter().find(|c| has_class(c, class))
}

/// The whitespace-collapsed text of `e`.
pub(crate) fn text(e: ElementRef) -> String {
    norm(&e.text().collect::<String>())
}

/// Text of `e`, leaving out the subtrees of elements with one of the `skip` classes.
pub(crate) fn text_skipping(e: ElementRef, skip: &[&str]) -> String {
    pub(crate) fn walk(e: ElementRef, skip: &[&str], out: &mut String) {
        for c in e.children() {
            match c.value() {
                Node::Text(t) => out.push_str(t),
                Node::Element(_) => {
                    if let Some(el) = ElementRef::wrap(c)
                        && !skip.iter().any(|s| has_class(&el, s))
                    {
                        walk(el, skip, out);
                    }
                }
                _ => {}
            }
        }
    }
    let mut out = String::new();
    walk(e, skip, &mut out);
    norm(&out)
}
