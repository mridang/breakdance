//! The property members of a phpDocumentor class page, as typed input.

use super::anchors::*;
use super::members::*;
use super::select::*;
use super::types::*;
use crate::php::input::{Literal, Prop};
use anyhow::Result;
use scraper::ElementRef;

/// One property member: visibility, flags, default and docblock. The type is not read: the page
/// shows one type for a property, which is its native type, its `@var` type or `mixed`, and the
/// page does not say which, so a native type is never invented from it.
pub(crate) fn property_value(m: &ElementRef) -> Result<Prop> {
    let h = member_head(m)?;
    let sig = h.sig;
    let sum = m.select(&sel("p.phpdocumentor-summary")).next();
    let pdef = sig
        .and_then(|s| {
            s.select(&sel(".phpdocumentor-signature__default-value"))
                .next()
        })
        .map(norm_text);
    Ok(Prop {
        name: h.name.trim_start_matches('$').to_string(),
        visibility: visibility(m).into(),
        is_static: flag(&h.words, "static"),
        readonly: flag(&h.words, "readonly"),
        has_default: pdef.is_some(),
        default: pdef.as_deref().map_or(Literal::Null, literal),
        doc_comment: doc_comment(sum),
        deprecated: deprecated_member(m),
    })
}
