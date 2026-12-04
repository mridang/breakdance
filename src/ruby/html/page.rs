//! Reads the page-level fields of a YARD class or module page: inheritance, mixins, the file, and
//! the summary entries.

use super::helpers::{kids, sel, text_skipping};
use crate::base::html::{Page, Source, has_class};

use scraper::ElementRef;
use std::collections::BTreeMap;

/// The summary entries of a page, by heading anchor: the visibility each carries and whether it is
/// deprecated.
pub(crate) type VisMap = BTreeMap<String, (Option<&'static str>, bool)>;

/// The `dd` of a field in the box at the top of a page (`Inherits:`, `Defined in:`, ...).
pub(crate) fn field<'a>(content: ElementRef<'a>, label: &str) -> Option<ElementRef<'a>> {
    for dl in content.select(&sel("dl")) {
        let items = kids(dl);
        for (i, dt) in items.iter().enumerate() {
            if dt.value().name() == "dt" && Source::Text.read(*dt) == label {
                return items.get(i + 1).copied();
            }
        }
    }
    None
}

/// Names listed in a field: its links, else its comma-separated text.
pub(crate) fn names(dd: ElementRef) -> Vec<String> {
    let links: Vec<String> = dd
        .select(&sel(".object_link"))
        .map(|e| Source::Text.read(e))
        .collect();
    if links.is_empty() {
        Source::Text
            .read(dd)
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect()
    } else {
        links
    }
}

/// Summary entries by heading anchor: the visibility class the entry carries (none when it
/// carries no visibility class), and whether the member is deprecated.
pub(crate) fn summary(content: ElementRef) -> VisMap {
    let mut out = BTreeMap::new();
    for li in content.select(&sel("ul.summary > li")) {
        let Some(href) = li
            .select(&sel("a"))
            .next()
            .and_then(|a| a.value().attr("href"))
        else {
            continue;
        };
        let vis = ["public", "protected", "private"]
            .into_iter()
            .find(|v| has_class(&li, v));
        out.insert(
            href.trim_start_matches('#').to_string(),
            (vis, has_class(&li, "deprecated")),
        );
    }
    out
}

/// `(kind, name)` when the page documents a class or a module.
pub(crate) fn page(doc: &Page) -> Option<(&'static str, String)> {
    let h1 = doc.select("#content h1").ok()?.into_iter().next()?;
    let title = text_skipping(h1, &["note"]);
    let (kind, name) = if let Some(n) = title.strip_prefix("Class: ") {
        ("class", n)
    } else if let Some(n) = title.strip_prefix("Module: ") {
        ("module", n)
    } else {
        return None;
    };
    let name = name.trim();
    (!name.is_empty() && !name.contains(' ')).then(|| (kind, name.to_string()))
}
