//! Collects the links of a type page: each linked type by its link text, and the page's own type.

use super::names::href_uid;
use super::text::all;
use crate::base::html::Source;
use super::types::Links;
use scraper::ElementRef;

/// Maps link text to uid for every linked type on the page, plus the page's own type name.
pub(crate) fn page_links(article: ElementRef<'_>, uid: &str) -> Links {
    let mut links = Links::new();
    for a in all(article, "a.xref") {
        let text = Source::Text.read(a);
        if text.is_empty() || !text.chars().all(|c| c.is_alphanumeric() || c == '_') {
            continue;
        }
        if let Some(u) = a.value().attr("href").and_then(|h| href_uid(h, &text)) {
            links.entry(text).or_insert(u);
        }
    }
    let own = uid
        .rsplit('.')
        .next()
        .unwrap_or(uid)
        .split('`')
        .next()
        .unwrap_or("")
        .to_string();
    links.entry(own).or_insert(uid.to_string());
    links
}
