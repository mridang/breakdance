//! The property members of a phpDocumentor class page, as the reader's JSON.

use super::anchors::*;
use super::members::*;
use super::select::*;
use super::types::*;
use anyhow::Result;
use scraper::ElementRef;
use serde_json::{Value, json};

/// One property member as the reader's JSON: visibility, flags, default and docblock. The type is
/// not read: the page shows one type for a property, which is its native type, its `@var` type or
/// `mixed`, and the page does not say which, so a native type is never invented from it.
pub(crate) fn property_value(m: &ElementRef) -> Result<Value> {
    let h = member_head(m)?;
    let sig = h.sig;
    let sum = m.select(&sel("p.phpdocumentor-summary")).next();
    let pdef = sig
        .and_then(|s| {
            s.select(&sel(".phpdocumentor-signature__default-value"))
                .next()
        })
        .map(norm_text);
    Ok(json!({
        "name": h.name.trim_start_matches('$'),
        "visibility": visibility(m),
        "static": flag(&h.words, "static"),
        "readonly": flag(&h.words, "readonly"),
        "promoted": false,
        "type": null,
        "hasDefault": pdef.is_some(),
        "default": pdef.map(|d| literal(&d)).unwrap_or(Value::Null),
        "docComment": doc_comment(sum),
        "deprecated": deprecated_member(m),
        "attributes": [],
    }))
}
