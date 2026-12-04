//! Reads the namespace, assembly and base and interface lists from the header of a type page.

use super::names::to_uid;
use super::text::{all, first};
use crate::base::html::Source;
use super::types::Links;
use scraper::ElementRef;

/// Reads the namespace and the assembly name from the page's `h6` headings.
pub(crate) fn page_header(article: ElementRef<'_>) -> (String, String) {
    let mut namespace = String::new();
    let mut assembly = String::new();
    for h6 in all(article, "h6") {
        let t = Source::Text.read(h6);
        if let Some(v) = t.strip_prefix("Namespace:") {
            namespace = v.trim().to_string();
        } else if let Some(v) = t.strip_prefix("Assembly:") {
            assembly = v.trim().trim_end_matches(".dll").to_string();
        }
    }
    (namespace, assembly)
}

/// Reads the base types, root first, and the implemented interfaces of a type page.
pub(crate) fn page_inheritance(
    article: ElementRef<'_>,
    links: &Links,
) -> (Vec<String>, Vec<String>) {
    let mut inherits: Vec<String> = vec![];
    for d in all(article, "div.inheritance > div") {
        if first(d, "span.xref").is_some() {
            break;
        }
        inherits.push(to_uid(&Source::Text.read(d), links, &[]));
    }
    let implements: Vec<String> = all(article, "div.implements > div")
        .into_iter()
        .map(|d| to_uid(&Source::Text.read(d), links, &[]))
        .collect();
    (inherits, implements)
}
