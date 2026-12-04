//! Rustdoc HTML conversion of skip_chrome, raw_text, push_text, where_of and others.

use super::*;
use crate::model::Deprecation;
use scraper::{ElementRef, Html};

/// Elements that are page chrome inside a signature or heading: where-clauses, comments,
/// anchors, the source link and stability badges.
pub(crate) fn skip_chrome(e: &ElementRef) -> bool {
    ["where", "comment", "anchor", "rightside", "src", "since"]
        .iter()
        .any(|c| has_class(e, c))
        || e.value().name() == "button"
}

/// Text under `e` with the descendants `skip` names left out. Not whitespace-normalised.
pub(crate) fn raw_text(e: ElementRef, skip: fn(&ElementRef) -> bool) -> String {
    let mut out = String::new();
    push_text(e, skip, &mut out);
    out
}

pub(crate) fn push_text(e: ElementRef, skip: fn(&ElementRef) -> bool, out: &mut String) {
    for child in e.children() {
        if let Some(t) = child.value().as_text() {
            out.push_str(t);
        } else if let Some(c) = ElementRef::wrap(child)
            && !skip(&c)
        {
            push_text(c, skip, out);
        }
    }
}

/// The first `.where` block under `e`, as text.
pub(crate) fn where_of(e: ElementRef) -> String {
    e.select(&sel(".where"))
        .next()
        .map(|w| collapse_whitespace(&raw_text(w, keep)))
        .unwrap_or_default()
}

/// True when `e` sits inside a member section (anything but the page's main section).
pub(crate) fn in_member(e: ElementRef) -> bool {
    e.ancestors()
        .filter_map(ElementRef::wrap)
        .any(|a| a.value().name() == "section" && a.value().attr("id") != Some("main-content"))
}

/// The first match of `selector` that belongs to the item itself, not to a member.
pub(crate) fn item_level<'a>(doc: &'a Html, selector: &str) -> Option<ElementRef<'a>> {
    doc.select(&sel(selector)).find(|e| !in_member(*e))
}

/// The docblock that follows a member (or a field). Members in a `<details>` have their
/// docblock after the `<summary>` that wraps them.
pub(crate) fn docs_of(e: ElementRef) -> Option<String> {
    let anchor = match e.parent().and_then(ElementRef::wrap) {
        Some(p) if p.value().name() == "summary" => p,
        _ => e,
    };
    let next = anchor.next_siblings().find_map(ElementRef::wrap)?;
    has_class(&next, "docblock").then(|| collapse_whitespace(&raw_text(next, keep)))
}

/// Deprecation badge of a member, if the member carries one.
pub(crate) fn dep_of(e: ElementRef) -> Option<Deprecation> {
    e.select(&sel(".stab.deprecated"))
        .next()
        .map(|d| deprecation(&collapse_whitespace(&raw_text(d, keep))))
}
