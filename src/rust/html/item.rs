//! Rustdoc HTML conversion of item.

use super::*;
use crate::model::{Symbol, Visibility};
use serde_json::json;

pub(crate) fn item(page: &Page, acc: &mut Acc, krate: &str) {
    let doc = &page.doc;
    let names = names_of(doc, krate);
    let id = format!("{}::{}", page.module, page.name);
    let mut sym = Symbol::new(id.clone(), item_kind(&page.kind), page.name.clone());
    sym.parent = Some(page.module.clone());
    sym.visibility = Visibility::Public;
    sym.internal = page.name.starts_with("__");
    sym.docs = doc
        .select(&sel("details.top-doc .docblock"))
        .next()
        .map(|d| collapse_whitespace(&raw_text(d, keep)));
    sym.deprecated = item_level(doc, ".stab.deprecated")
        .map(|d| deprecation(&collapse_whitespace(&raw_text(d, keep))));
    if let Some(p) = item_level(doc, ".stab.portability") {
        sym.ext.insert(
            "portability".into(),
            json!(collapse_whitespace(&raw_text(p, keep))),
        );
    }
    let decl_el = doc.select(&sel("pre.item-decl code")).next();
    let raw = decl_el.map(|e| raw_text(e, skip_where)).unwrap_or_default();
    let decl = collapse_whitespace(&raw);
    let wheres = decl_el.map(where_of).unwrap_or_default();
    if raw.contains("private fields") || raw.contains("fields omitted") {
        sym.ext.insert("has_stripped_fields".into(), json!(true));
    }
    if raw.contains("variants omitted") {
        sym.ext.insert("has_stripped_variants".into(), json!(true));
    }
    let attrs: Vec<String> = decl_el
        .map(|e| {
            e.select(&sel("div.code-attribute"))
                .map(|a| collapse_whitespace(&raw_text(a, keep)))
                .collect()
        })
        .unwrap_or_default();
    for line in &attrs {
        let ann = line
            .trim_start_matches("#[")
            .trim_end_matches(']')
            .to_string();
        if ann == "non_exhaustive" {
            sym.modifiers.push("non_exhaustive".into());
        }
        sym.annotations.push(ann);
    }

    let mut members = Acc::default();
    let base = Scope {
        krate,
        names: &names,
        params: vec![],
        self_id: None,
    };
    match page.kind.as_str() {
        "struct" | "enum" | "union" | "trait" | "traitalias" | "type" => item_struct(
            page,
            doc,
            &decl,
            &wheres,
            &id,
            &base,
            &mut sym,
            &mut members,
        ),
        "fn" => match callable(&decl) {
            Some(c) => {
                let sc = Scope {
                    params: c.generics.iter().map(|g| g.name.clone()).collect(),
                    ..base.clone()
                };
                apply_callable(&mut sym, &c, &sc);
                set_generics(&mut sym, &c.generics, &wheres, &sc);
            }
            None => acc.gap(&id, "function signature not parsed"),
        },
        "constant" | "static" => item_constant(page, &decl, &base, &mut sym),
        _ => {}
    }
    acc.symbols.push(sym);
    acc.symbols.append(&mut members.symbols);
    acc.unresolved.append(&mut members.unresolved);
}

#[cfg(test)]
#[path = "item.test.rs"]
mod tests;
