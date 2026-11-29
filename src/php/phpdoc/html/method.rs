//! The method members of a phpDocumentor class page. The constructor's `mixed` return is read as
//! no declared return type, because phpDocumentor prints `mixed` where none is declared.

use super::anchors::*;
use super::members::*;
use super::params::*;
use super::select::*;
use super::types::*;
use anyhow::Result;
use scraper::ElementRef;
use serde_json::{Value, json};

/// One method member as the reader's JSON. An interface method is abstract, and a constructor has
/// no declared return type.
pub(crate) fn method_value(m: &ElementRef, kind: &str) -> Result<Value> {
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
    let params = params_of(sig);
    Ok(json!({
        "name": h.name.clone(),
        "visibility": visibility(m),
        "static": flag(&h.words, "static"),
        "abstract": flag(&h.words, "abstract") || kind == "interface",
        "final": flag(&h.words, "final"),
        "returnByRef": false,
        "returnType": ret,
        "parameters": params,
        "docComment": doc_comment(sum),
        "deprecated": deprecated_member(m),
        "attributes": [],
        "line": line,
        "synthetic": false,
    }))
}
