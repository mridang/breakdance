//! Turns the parsed DocC pages into one symbol graph per module, in the shape the JSON path reads.

use super::generics::generics;
use super::links::{relationships, usr};
use super::page::{Page, parse_page};
use anyhow::{Result, bail};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// The module graphs of the pages. Links between pages resolve to the page they name, and a module
/// with no public API renders only its module page, which gives an empty graph rather than an
/// error.
pub(crate) fn graphs(pages: &[&str]) -> Result<Vec<Value>> {
    let parsed: Vec<Page> = pages.iter().filter_map(|p| parse_page(p)).collect();
    let mut by_url: BTreeMap<String, String> = BTreeMap::new();
    let mut keys: BTreeMap<String, &Page> = BTreeMap::new();
    for p in &parsed {
        let key = p.path.join("/");
        by_url.entry(p.url.clone()).or_insert_with(|| key.clone());
        keys.entry(key).or_insert(p);
    }
    let symbol_keys: BTreeSet<&String> = keys
        .iter()
        .filter(|(_, p)| p.kind != "module")
        .map(|(k, _)| k)
        .collect();
    if parsed.is_empty() {
        bail!("no DocC pages among the inputs (rendered documentation/<module>/... pages)");
    }
    let mut per_module: BTreeMap<String, (Vec<Value>, Vec<Value>)> = BTreeMap::new();
    for p in parsed.iter().filter(|p| p.kind == "module") {
        per_module.entry(p.path[0].clone()).or_default();
    }
    for (key, p) in &keys {
        if p.kind == "module" {
            continue;
        }
        let rels = relationships(key, p, &by_url, &symbol_keys);
        let sym = symbol(key, p);
        let entry = per_module.entry(p.path[0].clone()).or_default();
        entry.0.push(sym);
        entry.1.extend(rels);
    }
    Ok(per_module
        .into_iter()
        .map(|(module, (symbols, relationships))| module_graph(module, symbols, relationships))
        .collect())
}

/// The symbol record of one page, in the shape of a symbol-graph symbol.
fn symbol(key: &str, p: &Page) -> Value {
    let mut sym = json!({
        "kind": {"identifier": p.kind},
        "identifier": {"precise": usr(key)},
        "pathComponents": p.path[1..],
        "accessLevel": "public",
        "declarationFragments": p.decl,
        "availability": p.availability,
    });
    if let Some(g) = generics(&p.decl) {
        sym["swiftGenerics"] = g;
    }
    if !p.docs.is_empty() {
        sym["docComment"] =
            json!({"lines": p.docs.lines().map(|l| json!({"text": l})).collect::<Vec<_>>()});
    }
    sym
}

/// One module's symbol graph with the format header the JSON path expects.
fn module_graph(module: String, symbols: Vec<Value>, relationships: Vec<Value>) -> Value {
    json!({
        "metadata": {"formatVersion": {"major": 0, "minor": 6, "patch": 0}, "generator": "docc-html"},
        "module": {"name": module, "platform": {}},
        "symbols": symbols,
        "relationships": relationships,
    })
}
