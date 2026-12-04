//! Rustdoc HTML conversion of deprecation, non_empty, names_of, origin_of_path and others.

use super::*;
use crate::model::{Deprecation, Origin};
use scraper::ElementRef;
use std::collections::HashMap;

/// `Deprecated since 1.2.0: use x` or `Deprecated: x`.
pub(crate) fn deprecation(text: &str) -> Deprecation {
    let rest = text.trim_start_matches("Deprecated").trim_start();
    let (since, message) = match rest.strip_prefix("since ") {
        Some(r) => match r.split_once(':') {
            Some((s, m)) => (Some(s.trim().to_string()), non_empty(m)),
            None => (Some(r.trim().to_string()), None),
        },
        None => (None, non_empty(rest.strip_prefix(':').unwrap_or(""))),
    };
    Deprecation {
        message,
        since,
        for_removal: false,
    }
}

pub(crate) fn non_empty(s: &str) -> Option<String> {
    let t = s.trim();
    (!t.is_empty()).then(|| t.to_string())
}

/// Anchors that name a documented item: text to (origin, path). Built per page so a type name
/// in a signature resolves to the item it links to.
pub(crate) fn names_of(doc: &ElementRef, krate: &str) -> HashMap<String, (Origin, Option<String>)> {
    let mut m = HashMap::new();
    for a in doc.select(&sel("a[title]")) {
        let title = attr_of(&a, "title");
        let Some((kind, path)) = title.split_once(' ') else {
            continue;
        };
        if !LINK_KINDS.contains(&kind) {
            continue;
        }
        let text = collapse_whitespace(&raw_text(a, keep));
        if text.is_empty() || m.contains_key(&text) {
            continue;
        }
        let (origin, target) = origin_of_path(path, krate);
        m.insert(text, (origin, target));
    }
    m
}

pub(crate) fn origin_of_path(path: &str, krate: &str) -> (Origin, Option<String>) {
    let first = path.split("::").next().unwrap_or(path);
    if first == krate {
        (Origin::Internal, Some(path.to_string()))
    } else if STD_CRATES.contains(&first) {
        (Origin::Builtin, Some(path.to_string()))
    } else {
        (Origin::External, Some(path.to_string()))
    }
}

#[derive(Clone)]
pub(crate) struct Scope<'a> {
    pub(crate) krate: &'a str,
    pub(crate) names: &'a HashMap<String, (Origin, Option<String>)>,
    /// Generic parameters in scope (type, lifetime and const names).
    pub(crate) params: Vec<String>,
    pub(crate) self_id: Option<String>,
}
