//! Rustdoc HTML conversion of the `item_struct` item kind.

use super::*;
use crate::model::Symbol;
use scraper::ElementRef;
use serde_json::json;

/// Fills the symbol of a `struct` item.
pub(crate) fn item_struct(
    page: &Page,
    doc: &ElementRef,
    decl: &str,
    wheres: &String,
    id: &String,
    base: &Scope<'_>,
    sym: &mut Symbol,
    members: &mut Acc,
) {
    let kw = if page.kind == "traitalias" {
        "trait"
    } else {
        page.kind.as_str()
    };
    let head = format!("{kw} {}", page.name);
    let rest = decl
        .split_once(&head)
        .map(|x| x.1)
        .unwrap_or("")
        .trim_start();
    let (gens, after) = leading_generics(rest);
    let after = after.trim_start();
    let sc = Scope {
        params: gens.iter().map(|g| g.name.clone()).collect(),
        self_id: Some(id.clone()),
        ..base.clone()
    };
    set_generics(sym, &gens, &wheres, &sc);
    match kw {
        "struct" => {
            let shape = if after.starts_with('{') {
                "plain"
            } else if after.starts_with('(') {
                "tuple"
            } else {
                "unit"
            };
            sym.ext.insert("struct_kind".into(), json!(shape));
            fields(doc, &sc, &id, members);
        }
        "union" => fields(doc, &sc, &id, members),
        "enum" => variants(doc, &sc, &id, members),
        "trait" => {
            supertraits(after, wheres, &sc, &mut sym.supertypes);
            if decl.contains("unsafe trait") {
                sym.modifiers.push("unsafe".into());
            }
            if decl.contains("auto trait") {
                sym.modifiers.push("auto".into());
            }
            for m in doc.select(&sel("div.methods > section")) {
                let provided = attr_of(&m, "id").starts_with("method.");
                assoc(m, &sc, &id, None, provided, members);
            }
            if let Some(d) = doc.select(&sel(".dyn-compatibility-info")).next() {
                let t = collapse_whitespace(&raw_text(d, keep));
                if t.contains("not dyn compatible") || t.contains("not object safe") {
                    sym.ext.insert("dyn_compatible".into(), json!(false));
                } else if t.contains("dyn compatible") || t.contains("object safe") {
                    sym.ext.insert("dyn_compatible".into(), json!(true));
                }
            }
        }
        _ => {
            if let Some(t) = after.strip_prefix('=') {
                sym.ty = Some(type_ref(t.trim().trim_end_matches(';'), &sc));
            }
        }
    }
    if kw != "type" {
        impls(doc, &sc, &id, sym, members);
    }
}
