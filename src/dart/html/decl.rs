//! Reads one declaration page (a class, mixin, enum, extension or extension type) into an entry.

use super::super::json::Obj;
use super::context::Cx;
use super::decl_members::decl_members;
use super::dom::sel;
use super::entries::{Sig, entry};
use super::inheritance::decl_inheritance;
use super::summary::doc_lines;
use super::typeparams::type_params;
use crate::base::html::{Entry, Source};
use scraper::ElementRef;
use serde_json::{Value, json};

/// Reads a declaration page into an entry whose signature is its dump object and whose members are
/// the entries of its summary rows. The name, docs, modifiers, type parameters and supertypes are
/// read from the main content of `doc`.
pub(super) fn decl_page(
    doc: ElementRef,
    kind: &str,
    name: &str,
    cx: &mut Cx,
) -> Option<Entry<Sig>> {
    let main = doc.select(&sel("#dartdoc-main-content")).next()?;
    let kind = match kind {
        "class" => "class",
        "mixin" => "mixin",
        "enum" => "enum",
        "extension" => "extension",
        "extension-type" => "extension-type",
        _ => return None,
    };
    cx.tparams = type_params(main)
        .iter()
        .filter_map(|t| t.get("name").and_then(Value::as_str).map(String::from))
        .collect();
    let mut o = Obj::new();
    o.insert("name".into(), json!(name));
    o.insert("kind".into(), json!(kind));
    decl_docs(main, &mut o);
    decl_inheritance(main, &mut o, cx);
    let mut e = entry(kind, o);
    e.members = decl_members(main, name, kind == "enum", cx);
    Some(e)
}

/// Adds the docs, the modifier badges and the type parameters of a declaration.
fn decl_docs(main: ElementRef, o: &mut Obj) {
    let paras = sel("p, pre");
    let docs: Vec<String> = main
        .select(&sel("section.desc"))
        .flat_map(|d| {
            d.select(&paras)
                .map(|p| p.text().collect::<String>())
                .collect::<Vec<_>>()
        })
        .map(|p| p.trim().to_string())
        .collect();
    if !docs.is_empty() {
        o.insert("doc".into(), json!(doc_lines(&docs.join("\n\n"))));
    }
    for f in main.select(&sel("h1 a.feature")) {
        let key = match Source::Text.read(f).as_str() {
            "abstract" => "abstract",
            "interface" => "interface",
            "base" => "base",
            "final" => "final",
            "sealed" => "sealed",
            "mixin" => "mixinClass",
            _ => continue,
        };
        o.insert(key.into(), json!(true));
    }
    let tps = type_params(main);
    if !tps.is_empty() {
        o.insert("typeParameters".into(), Value::Array(tps));
    }
}
