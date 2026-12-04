//! Rustdoc HTML conversion of module.

use super::*;
use crate::model::{Kind, Symbol, Visibility};
use serde_json::json;

pub(crate) fn module(page: &Page, acc: &mut Acc, krate: &str) {
    let doc = &page.doc;
    let path = page.module.clone();
    let is_root = path == krate;
    let mut sym = Symbol::new(path.clone(), Kind::Package, page.name.clone());
    sym.visibility = Visibility::Public;
    sym.parent = if is_root {
        None
    } else {
        path.rsplit_once("::").map(|(p, _)| p.to_string())
    };
    sym.ext.insert(
        "rust_kind".into(),
        json!(if is_root { "crate" } else { "module" }),
    );
    sym.docs = doc
        .select(&sel("details.top-doc .docblock"))
        .next()
        .map(|d| collapse_whitespace(&raw_text(d, keep)));
    if is_root {
        if let Some(v) = doc.select(&sel(".sidebar-crate .version")).next() {
            sym.ext.insert(
                "crate_version".into(),
                json!(collapse_whitespace(&raw_text(v, keep))),
            );
        }
        sym.ext.insert("html_gaps".into(), json!(GAPS));
    }
    for dt in doc.select(&sel("dl.reexports > dt")) {
        let spec = collapse_whitespace(&raw_text(dt, keep));
        let spec = spec
            .trim_start_matches("pub ")
            .trim_start_matches("use ")
            .trim_end_matches(';')
            .trim()
            .to_string();
        if spec.ends_with('*') {
            continue;
        }
        let (src, alias) = match spec.split_once(" as ") {
            Some((s, a)) => (s.trim().to_string(), Some(a.trim().to_string())),
            None => (spec.clone(), None),
        };
        let last = src.rsplit("::").next().unwrap_or(&src).to_string();
        let export_name = alias.unwrap_or(last.clone());
        let export = format!("{path}::{export_name}");
        let target = dt
            .select(&sel("a[title]"))
            .next()
            .map(|a| attr_of(&a, "title"))
            .and_then(|t| t.split_once(' ').map(|(_, p)| p.to_string()));
        match target {
            Some(t) if t.split("::").next() == Some(krate) => acc.reexports.push((t, export)),
            Some(t) => {
                let mut s = Symbol::new(export.clone(), Kind::Other, export_name);
                s.parent = Some(path.clone());
                s.visibility = Visibility::Public;
                s.ext.insert("reexport_of".into(), json!(t));
                acc.symbols.push(s);
            }
            None => acc.gap(&export, "re-export without a link to its item"),
        }
    }
    acc.symbols.push(sym);
}
