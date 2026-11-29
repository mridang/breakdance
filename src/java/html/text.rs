//! Text helpers for the javadoc HTML reader: whitespace, qualified type text and links.

use scraper::{ElementRef, Selector};

pub(crate) fn sel(s: &str) -> Selector {
    Selector::parse(s).expect("static selector")
}

/// Collapses whitespace, including the `&nbsp;` javadoc puts between a type and a name.
pub(crate) fn norm(s: &str) -> String {
    s.replace('\u{a0}', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) fn text_of(e: ElementRef) -> String {
    norm(&e.text().collect::<String>())
}

pub(crate) fn words(s: &str) -> Vec<String> {
    norm(s)
        .split(' ')
        .filter(|w| !w.is_empty())
        .map(String::from)
        .collect()
}

/// A type as the JSON dump writes it: spaces after commas inside `<...>` are dropped.
pub(crate) fn ty_text(s: &str) -> String {
    norm(s).replace(", ", ",")
}

/// The text of `e` with each type link replaced by its qualified name.
pub(crate) fn qtext(e: ElementRef) -> String {
    let mut out = String::new();
    for child in e.children() {
        if let Some(t) = child.value().as_text() {
            out.push_str(t);
        } else if let Some(c) = ElementRef::wrap(child) {
            if c.value().name() == "a" {
                out.push_str(&link_name(c));
            } else {
                out.push_str(&qtext(c));
            }
        }
    }
    out
}

/// The qualified name a link stands for, from its `title` ("class or interface in java.lang")
/// and the file it points at. Anchors (members, type parameters) and unknown links keep their text.
pub(crate) fn link_name(a: ElementRef) -> String {
    let shown = text_of(a);
    let href = a.value().attr("href").unwrap_or("");
    let title = a.value().attr("title").unwrap_or("");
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
