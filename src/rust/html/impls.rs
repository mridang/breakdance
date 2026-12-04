//! Rustdoc HTML conversion of impls, header_of, impl_members.

use super::*;
use crate::model::Symbol;
use scraper::{ElementRef, Html};
use serde_json::{Value, json};

/// Inherent impls become members of the type; trait impls become supertypes (`implements`)
/// and detail in `ext["trait_impls"]`. Auto-trait and blanket impls are listed by name in
/// `ext["auto_traits"]` and `ext["blanket_impls"]`, the JSON path drops them.
pub(crate) fn impls(doc: &Html, sc: &Scope, path: &str, sym: &mut Symbol, out: &mut Acc) {
    for sec in doc.select(&sel("#implementations-list section.impl")) {
        inherent(sec, sc, path, out);
    }
    let mut list = vec![];
    for sec in doc.select(&sel("#trait-implementations-list section.impl")) {
        trait_impl(sec, sc, sym, &mut list);
    }
    if !list.is_empty() {
        sym.ext.insert("trait_impls".into(), Value::Array(list));
    }
    let mut autos = vec![];
    for sec in doc.select(&sel("#synthetic-implementations-list section.impl")) {
        let Some(header) = header_of(sec) else {
            continue;
        };
        let (_, rest) = impl_header(&header);
        if let Some(i) = find_top(&rest, " for ") {
            autos.push(rest[..i].trim().to_string());
        }
    }
    if !autos.is_empty() {
        sym.ext.insert("auto_traits".into(), json!(autos));
    }
    let blankets: Vec<String> = doc
        .select(&sel("#blanket-implementations-list section.impl"))
        .filter_map(header_of)
        .collect();
    if !blankets.is_empty() {
        sym.ext.insert("blanket_impls".into(), json!(blankets));
    }
}

pub(crate) fn header_of(sec: ElementRef) -> Option<String> {
    sec.select(&sel("h3.code-header"))
        .next()
        .map(|h| collapse_whitespace(&raw_text(h, skip_where)))
}

/// Member sections of an impl. rustdoc wraps each impl in a `details` whose `.impl-items` block
/// holds the members, so they are not descendants of the `section.impl` itself.
pub(crate) fn impl_members(sec: ElementRef) -> Vec<ElementRef> {
    let members = "section.method, section.associatedtype, section.associatedconstant";
    let details = sec
        .ancestors()
        .filter_map(ElementRef::wrap)
        .find(|a| a.value().name() == "details");
    match details {
        Some(d) => d
            .select(&sel(&format!(
                ".impl-items {}",
                members.replace(", ", ", .impl-items ")
            )))
            .collect(),
        None => sec
            .next_siblings()
            .filter_map(ElementRef::wrap)
            .find(|a| has_class(a, "impl-items"))
            .map(|items| items.select(&sel(members)).collect())
            .unwrap_or_default(),
    }
}
