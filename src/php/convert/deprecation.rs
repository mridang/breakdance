//! Deprecation of a declaration, read from its docblock tag or the page's deprecated flag.

use crate::model::*;
use crate::php::convert::doc::*;

/// The deprecation of a symbol, read from its docblock `@deprecated` tag or the page's flag.
pub(crate) fn deprecation(doc: Option<&Doc>, flag: bool) -> Option<Deprecation> {
    let tag = doc.and_then(|d| d.tags.iter().find(|t| t.name == "deprecated"));
    if tag.is_none() && !flag {
        return None;
    }
    let mut since = None;
    let mut message = None;
    if let Some(t) = tag {
        let b = t.body.trim();
        let (first, rest) = b.split_once(' ').unwrap_or((b, ""));
        if first.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            since = Some(first.to_string());
            if !rest.is_empty() {
                message = Some(rest.trim().to_string());
            }
        } else if !b.is_empty() {
            message = Some(b.to_string());
        }
    }
    Some(Deprecation {
        message,
        since,
        for_removal: false,
    })
}
