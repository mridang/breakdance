//! The method members of a phpDocumentor class page. The constructor's `mixed` return is read as
//! no declared return type, because phpDocumentor prints `mixed` where none is declared.

use super::anchors::*;
use super::members::*;
use super::params::*;
use super::select::*;
use super::types::*;
use crate::php::input::{ClassKind, Method};
use anyhow::Result;
use scraper::ElementRef;

/// One method member. An interface method is abstract, and a constructor has no declared return
/// type.
pub(crate) fn method_value(m: &ElementRef, kind: ClassKind) -> Result<Method> {
    let h = member_head(m)?;
    let sig = h.sig;
    let sum = m.select(&sel("p.phpdocumentor-summary")).next();
    let (_, line) = found_in(
        m.select(&sel("aside.phpdocumentor-element-found-in"))
            .next(),
    );
    let sig_ret = sig.and_then(|s| {
        s.select(&sel(".phpdocumentor-signature__response_type"))
            .next()
    });
    let ret = if h.name == "__construct" {
        None
    } else {
        sig_ret.and_then(|r| ty(&type_text(r)))
    };
    Ok(Method {
        visibility: visibility(m).into(),
        is_static: flag(&h.words, "static"),
        is_abstract: flag(&h.words, "abstract") || kind == ClassKind::Interface,
        is_final: flag(&h.words, "final"),
        return_type: ret,
        parameters: params_of(sig),
        doc_comment: doc_comment(sum),
        deprecated: deprecated_member(m),
        line,
        name: h.name,
    })
}
