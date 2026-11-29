//! Deprecation of a declaration, read from its docblock tag, its attribute or the emitter flag.

use crate::model::*;
use crate::php::json::doc::*;
use crate::php::json::members::*;

/// The deprecation of a symbol, read from its docblock tag, its attribute or the emitter flag.
pub(crate) fn deprecation(doc: Option<&Doc>, flag: bool, attrs: &[Attr]) -> Option<Deprecation> {
    let tag = doc.and_then(|d| d.tags.iter().find(|t| t.name == "deprecated"));
    let attr = attrs.iter().find(|a| {
        a.name
            .trim_start_matches('\\')
            .eq_ignore_ascii_case("Deprecated")
    });
    if tag.is_none() && attr.is_none() && !flag {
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
    if message.is_none()
        && let Some(a) = attr
    {
        message = a
            .args
            .get("message")
            .or_else(|| a.args.get("0"))
            .and_then(|v| v.as_str())
            .map(String::from);
    }
    Some(Deprecation {
        message,
        since,
        for_removal: false,
    })
}
