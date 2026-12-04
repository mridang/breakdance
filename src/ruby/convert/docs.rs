//! Reads a symbol's documentation facts from its YARD tags: internal marks, deprecation,
//! annotations and examples.

use crate::model::Deprecation;
use crate::ruby::dump::Tag;
use crate::ruby::text::norm;
use serde_json::{Value, json};

/// True when the docstring carries `:nodoc:`, or a tag marks the symbol private.
pub(crate) fn is_internal(doc: &str, tags: &[Tag]) -> bool {
    doc.contains(":nodoc:")
        || tags.iter().any(|t| {
            let n = t.tag.as_deref();
            n == Some("private")
                || (n == Some("api") && t.text.as_deref().map(str::trim) == Some("private"))
        })
}

/// The docstring without the `:nodoc:` marks, or none when nothing is left.
pub(crate) fn clean_doc(doc: &str) -> Option<String> {
    let d = doc.replace(":nodoc:", "");
    let d = d.trim();
    (!d.is_empty()).then(|| d.to_string())
}

/// The deprecation record from a `@deprecated` tag or a deprecated flag, or none.
pub(crate) fn deprecation(deprecated: bool, tags: &[Tag]) -> Option<Deprecation> {
    let tag = tags.iter().find(|t| t.tag.as_deref() == Some("deprecated"));
    if !deprecated && tag.is_none() {
        return None;
    }
    let message = tag
        .and_then(|t| t.text.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    Some(Deprecation {
        message: message.map(String::from),
        since: None,
        for_removal: false,
    })
}

/// The YARD tags that have no model slot, kept as `@tag text` annotations.
pub(crate) fn tag_annotations(tags: &[Tag]) -> Vec<String> {
    const MAPPED: &[&str] = &[
        "param",
        "return",
        "raise",
        "deprecated",
        "example",
        "option",
        "yieldparam",
        "yieldreturn",
    ];
    let mut v: Vec<String> = tags
        .iter()
        .filter(|t| !MAPPED.contains(&t.tag.as_deref().unwrap_or("")))
        .map(|t| {
            norm(&format!(
                "@{} {}",
                t.tag.as_deref().unwrap_or(""),
                t.text.as_deref().unwrap_or("")
            ))
        })
        .collect();
    v.dedup();
    v
}

/// The `@example` tags as a JSON array, or none when there are none.
pub(crate) fn examples(tags: &[Tag]) -> Option<Value> {
    let ex: Vec<Value> = tags
        .iter()
        .filter(|t| t.tag.as_deref() == Some("example"))
        .map(|t| json!({"name": t.name, "text": t.text}))
        .collect();
    (!ex.is_empty()).then_some(Value::Array(ex))
}
