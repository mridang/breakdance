//! The annotations a symbol carries: what they say about visibility, internal use and deprecation.

use crate::model::Deprecation;

/// The annotations of one symbol, as they are written (`Deprecated('use x')`).
pub(super) struct Annotations<'a>(&'a [String]);

impl<'a> Annotations<'a> {
    /// The annotations of a symbol.
    pub(super) fn new(list: &'a [String]) -> Self {
        Self(list)
    }

    /// Whether an annotation marks the symbol as internal.
    pub(super) fn is_internal(&self) -> bool {
        self.0
            .iter()
            .any(|a| matches!(ann_name(a), "internal" | "visibleForTesting"))
    }

    /// Whether an annotation marks the symbol as protected.
    pub(super) fn is_protected(&self) -> bool {
        self.0.iter().any(|a| ann_name(a) == "protected")
    }

    /// The deprecation of the symbol: from its `deprecated` badge, or from a `Deprecated`
    /// annotation and its message.
    pub(super) fn deprecation(&self, deprecated: bool) -> Option<Deprecation> {
        let ann = self
            .0
            .iter()
            .find(|a| ann_name(a) == "Deprecated" || a.as_str() == "deprecated");
        if !deprecated && ann.is_none() {
            return None;
        }
        let message = ann.and_then(|a| a.find('(').and_then(|i| string_literal(&a[i + 1..])));
        Some(Deprecation {
            message,
            since: None,
            for_removal: false,
        })
    }
}

/// The name of an annotation: without its arguments and its library prefix.
fn ann_name(a: &str) -> &str {
    let n = a.split('(').next().unwrap_or(a).trim();
    n.rsplit('.').next().unwrap_or(n)
}

/// The text of the string literal an annotation argument starts with.
fn string_literal(src: &str) -> Option<String> {
    let src = src.trim().trim_start_matches("message:").trim();
    let src = src.strip_prefix('r').unwrap_or(src);
    let q = src.chars().next().filter(|c| *c == '\'' || *c == '"')?;
    let rest = &src[1..];
    let end = rest.find(q)?;
    Some(rest[..end].to_string())
}
