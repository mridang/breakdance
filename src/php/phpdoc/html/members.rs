//! The members of a phpDocumentor class page: the name and the leading words of each member
//! declaration, and the JSON of each constant.

use super::anchors::*;
use super::select::*;
use super::types::*;
use anyhow::{Context, Result};
use scraper::ElementRef;
use serde_json::{Value, json};

/// One member declaration: its signature element, its name and the words before the name.
pub(crate) struct Head<'a> {
    /// The `code.phpdocumentor-signature` element, when the page has one.
    pub(crate) sig: Option<ElementRef<'a>>,
    /// The member name, without a leading `$` for properties.
    pub(crate) name: String,
    /// The words of the declaration before the name, such as `public static`.
    pub(crate) words: Vec<String>,
}

/// Reads the signature, name and leading words of one member. A member without a name is an error.
pub(crate) fn member_head<'a>(m: &ElementRef<'a>) -> Result<Head<'a>> {
    let sig = m.select(&sel("code.phpdocumentor-signature")).next();
    let name_el = sig.and_then(|s| s.select(&sel(".phpdocumentor-signature__name")).next());
    let name = name_el
        .map(norm_text)
        .or_else(|| {
            m.select(&sel(".phpdocumentor-element__name"))
                .next()
                .map(norm_text)
        })
        .context("member without a name")?;
    let head = sig.map(|s| text_before(s, name_el)).unwrap_or_default();
    let words = head.split_whitespace().map(str::to_string).collect();
    Ok(Head { sig, name, words })
}

/// The text of a signature before its name element, so a name that also occurs in the flag words
/// (a method `a` in `public static a()`) cannot cut the flags short.
fn text_before(sig: ElementRef, name_el: Option<ElementRef>) -> String {
    let mut head = String::new();
    for node in sig.descendants() {
        if name_el.is_some_and(|n| n.id() == node.id()) {
            break;
        }
        if let Some(t) = node.value().as_text() {
            head.push_str(t);
        }
    }
    head
}

/// Whether one of the words of a declaration is `word`.
pub(crate) fn flag(words: &[String], word: &str) -> bool {
    words.iter().any(|w| w == word)
}

/// Whether a member is deprecated: a `deprecated` token on its element or a `deprecated` label.
pub(crate) fn deprecated_member(m: &ElementRef) -> bool {
    has(m, "deprecated")
        || m.select(&sel(".phpdocumentor-label"))
            .any(|l| norm_text(l).to_lowercase().contains("deprecated"))
}

/// One constant member as the reader's JSON: visibility, final flag, type, value and docblock.
pub(crate) fn constant_value(m: &ElementRef) -> Result<Value> {
    let h = member_head(m)?;
    let sig = h.sig;
    let sum = m.select(&sel("p.phpdocumentor-summary")).next();
    let cty = sig
        .and_then(|s| s.select(&sel(".phpdocumentor-signature__type")).next())
        .map(type_text)
        .unwrap_or_default();
    let cval = sig
        .and_then(|s| {
            s.select(&sel(".phpdocumentor-signature__default-value"))
                .next()
        })
        .map(norm_text)
        .unwrap_or_default();
    Ok(json!({
        "name": h.name,
        "visibility": visibility(m),
        "final": flag(&h.words, "final"),
        "type": ty(&cty),
        "value": literal(&cval),
        "docComment": doc_comment(sum),
        "deprecated": deprecated_member(m),
        "attributes": [],
    }))
}
