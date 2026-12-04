//! Reads one declaration page (a class, mixin, enum, extension or extension type) into its dump
//! object.

use super::super::json::Obj;
use super::context::Cx;
use super::decl_members::decl_members;
use super::dom::sel;
use super::inheritance::decl_inheritance;
use super::summary::doc_lines;
use super::typeparams::type_params;
use crate::base::html::Source;
use scraper::{ElementRef, Html};
use serde_json::{Value, json};

/// Reads a declaration page: the section it belongs to and its dump object. The name, docs,
/// modifiers, type parameters, supertypes and members are read from the main content of `doc`.
pub(super) fn decl_page(
    doc: &Html,
    kind: &str,
    name: &str,
    cx: &mut Cx,
) -> Option<(&'static str, Obj)> {
    let main = doc.select(&sel("#dartdoc-main-content")).next()?;
    let section = match kind {
        "class" => "classes",
        "mixin" => "mixins",
        "enum" => "enums",
        "extension" => "extensions",
        "extension-type" => "extensionTypes",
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
    decl_members(main, name, kind == "enum", cx, &mut o);
    Some((section, o))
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
