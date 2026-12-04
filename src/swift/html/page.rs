//! One rendered DocC page: its canonical path, its declaration and the facts the JSON path reads.

use super::badges::{availability, requirement};
use super::dom::sel;
use super::fragments::fragments;
use super::kind::kind_for;
use super::prose::{docs, supers};
use crate::base::html::Source;
use scraper::Html;
use serde_json::Value;

/// A rendered page that documents a module or a symbol.
pub(super) struct Page {
    /// Canonical names: the module, the breadcrumb, then the title.
    pub(super) path: Vec<String>,
    /// `module`, or a `swift.*` kind from the eyebrow.
    pub(super) kind: &'static str,
    /// Lowercase path of the canonical URL (`documentation/` onward), used to match links.
    pub(super) url: String,
    /// The declaration fragments.
    pub(super) decl: Vec<Value>,
    /// The availability entries: platform versions and an unconditional deprecation badge.
    pub(super) availability: Vec<Value>,
    /// `requirementOf` or `optionalRequirementOf` when the page carries a requirement badge.
    pub(super) requirement: Option<&'static str>,
    /// The prose, one paragraph per line.
    pub(super) docs: String,
    /// (relationship kind, link to an input page if any, text as shown).
    pub(super) supers: Vec<(&'static str, Option<String>, String)>,
}

/// Reads one page into a [`Page`], or returns `None` for a page that does not document a symbol.
pub(super) fn parse_page(src: &str) -> Option<Page> {
    let doc = Html::parse_document(src);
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
    let path = canonical_path(ancestors, title);
    let mut decl = Vec::new();
    if let Some(c) = doc
        .select(&sel("section.declaration pre.source code"))
        .next()
    {
        fragments(c, &mut decl);
    }
    let decl_text = decl
        .iter()
        .filter_map(|f| f.get("spelling").and_then(Value::as_str))
        .collect::<String>();
    let kind = kind_for(&eyebrow, path.len() > 1, &decl_text)?;
    Some(Page {
        path,
        kind,
        url,
        decl,
        availability: availability(&doc),
        requirement: requirement(&doc),
        docs: docs(&doc),
        supers: supers(&doc),
    })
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
