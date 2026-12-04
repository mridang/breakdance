//! The symbol record of one page, in the shape of a symbol-graph symbol.

use super::generics::generics;
use super::links::usr;
use super::path::components;
use super::sig::SwiftSig;
use crate::base::html::Entry;
use serde_json::{Value, json};

/// The symbol record of one page.
pub(super) fn symbol(key: &str, p: &Entry<SwiftSig>) -> Value {
    let decl: Vec<Value> = p.sig.decl.iter().map(|f| f.to_json()).collect();
    let mut availability: Vec<Value> = p
        .sig
        .platforms
        .iter()
        .map(|v| json!({"domain": v.domain, "introduced": {"major": v.major, "minor": v.minor}}))
        .collect();
    if p.sig.deprecated {
        availability.push(json!({"domain": "*", "isUnconditionallyDeprecated": true}));
    }
    let mut sym = json!({
        "kind": {"identifier": p.kind},
        "identifier": {"precise": usr(key)},
        "pathComponents": components(p)[1..],
        "accessLevel": "public",
        "declarationFragments": decl,
        "availability": availability,
    });
    if let Some(g) = generics(&p.sig.decl) {
        sym["swiftGenerics"] = g;
    }
    if let Some(docs) = &p.docs {
        sym["docComment"] =
            json!({"lines": docs.lines().map(|l| json!({"text": l})).collect::<Vec<_>>()});
    }
    sym
}
