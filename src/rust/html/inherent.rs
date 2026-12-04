//! Rustdoc HTML conversion of inherent, trait_impl.

use super::*;
use crate::model::{Supertype, Symbol};
use scraper::ElementRef;
use serde_json::{Value, json};

pub(crate) fn inherent(sec: ElementRef, sc: &Scope, path: &str, out: &mut Acc) {
    let Some(h3) = sec.select(&sel("h3.code-header")).next() else {
        return;
    };
    let header = collapse_whitespace(&raw_text(h3, skip_where));
    let (igen, rest) = impl_header(&header);
    let isc = sc.with(
        &generic_list(&igen)
            .iter()
            .map(|g| g.name.clone())
            .collect::<Vec<_>>(),
    );
    let iwhere = where_of(h3);
    for m in impl_members(sec) {
        assoc(
            m,
            &isc,
            path,
            Some((rest.as_str(), igen.as_str(), iwhere.as_str())),
            false,
            out,
        );
    }
}

pub(crate) fn trait_impl(sec: ElementRef, sc: &Scope, sym: &mut Symbol, list: &mut Vec<Value>) {
    let Some(h3) = sec.select(&sel("h3.code-header")).next() else {
        return;
    };
    let header = collapse_whitespace(&raw_text(h3, skip_where));
    let (igen, rest) = impl_header(&header);
    let negative = rest.starts_with('!');
    let rest = rest.trim_start_matches('!').trim_start();
    let Some(i) = find_top(rest, " for ") else {
        return;
    };
    let trait_text = rest[..i].trim().to_string();
    let isc = sc.with(
        &generic_list(&igen)
            .iter()
            .map(|g| g.name.clone())
            .collect::<Vec<_>>(),
    );
    sym.supertypes.push(Supertype {
        relation: if negative {
            "not_implements".into()
        } else {
            "implements".into()
        },
        ty: type_ref(&trait_text, &isc),
    });
    let items: Vec<String> = impl_members(sec)
        .into_iter()
        .map(|m| {
            attr_of(&m, "id")
                .split_once('.')
                .map_or(String::new(), |x| x.1.to_string())
        })
        .collect();
    list.push(json!({
        "trait": trait_text,
        "generics": igen,
        "where": where_of(h3),
        "items": items,
    }));
}
