//! One rendered DocC page read into an entry: its canonical path, declaration and badges.

use super::badges::{deprecated, platforms, requirement};
use super::dom::sel;
use super::fragments::fragments;
use super::kind::kind_for;
use super::prose::{docs, supers};
use super::sig::SwiftSig;
use crate::base::html::{Entry, Page, Source};

/// Reads one page into an entry, or returns `None` for a page that does not document a symbol.
pub(super) fn read_page(page: &Page) -> Option<Entry<SwiftSig>> {
    let doc = page.root();
    let eyebrow = doc
        .select(&sel(".topictitle .eyebrow"))
        .next()
        .map(|e| Source::Text.read(e))?;
    let title = doc
        .select(&sel(".topictitle h1.title"))
        .next()
        .map(|e| Source::Text.read(e))?;
    let url = doc
        .select(&sel("meta[property='og:url']"))
        .next()
        .and_then(|m| m.value().attr("content"))
        .and_then(super::dom::url_key)?;
    let ancestors: Vec<String> = doc
        .select(&sel(".hierarchy-item a.parent"))
        .map(|e| Source::Text.read(e))
        .collect();
    let components = canonical_path(ancestors, title);
    let mut decl = Vec::new();
    if let Some(c) = doc
        .select(&sel("section.declaration pre.source code"))
        .next()
    {
        fragments(c, &mut decl);
    }
    let decl_text = decl.iter().map(|f| f.spelling.as_str()).collect::<String>();
    let kind = kind_for(&eyebrow, components.len() > 1, &decl_text)?;
    let name = components.last().cloned().unwrap_or_default();
    let prose = docs(doc);
    let (supers, bases): (Vec<_>, Vec<_>) = supers(doc).into_iter().unzip();
    let sig = SwiftSig {
        url,
        decl,
        platforms: platforms(doc),
        deprecated: deprecated(doc),
        requirement: requirement(doc),
        supers,
    };
    let mut entry = Entry::new(kind, components.join("."), vec![], sig);
    entry.name = name;
    entry.bases = bases;
    entry.docs = (!prose.is_empty()).then_some(prose);
    Some(entry)
}

/// The canonical path: the breadcrumb, then the symbol's own name. A member's title carries its
/// container (`Mode.fast`), so that prefix is removed.
fn canonical_path(ancestors: Vec<String>, title: String) -> Vec<String> {
    let containers = ancestors.iter().skip(1).cloned().collect::<Vec<_>>();
    let own = [
        containers.join("."),
        containers.last().cloned().unwrap_or_default(),
    ]
    .iter()
    .filter(|p| !p.is_empty())
    .find_map(|p| title.strip_prefix(&format!("{p}.")))
    .map(str::to_string)
    .unwrap_or(title);
    let mut path = ancestors;
    path.push(own);
    path
}
