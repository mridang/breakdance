//! Rustdoc HTML conversion of adapt.

use super::*;
use crate::base::html::{Page as Doc, Reader};
use crate::model::{SCHEMA_VERSION, Snapshot, SourceInfo, Unresolved};
use anyhow::{Context, Result, bail};
use serde_json::json;
use std::collections::BTreeSet;

/// Converts the rustdoc HTML pages of one crate into a snapshot; see `parser::adapt_html`.
pub fn adapt(pages: &[&str]) -> Result<Snapshot> {
    let reader = Reader {
        dialect: RustDialect,
    };
    let mut parsed = vec![];
    for p in pages {
        parsed.extend(reader.objects(&Doc::parse(p))?);
    }
    if parsed.is_empty() {
        bail!("rust: no rustdoc HTML pages in the input (pass the .html files `cargo doc` writes)");
    }
    let root = parsed
        .iter()
        .find(|p| p.extra.get("rust_kind").is_some_and(|k| k == "crate"))
        .context("rust: no crate root page (index.html) among the pages")?;
    let krate = root.path.clone();
    let version = root.sig.version.clone();
    let mut acc = Acc::default();
    for mut p in parsed {
        acc.unresolved.append(&mut p.sig.unresolved);
        acc.reexports.append(&mut p.sig.reexports);
        acc.symbols.extend(symbols_of(p));
    }
    let mut symbols = std::mem::take(&mut acc.symbols);
    let mut unresolved = std::mem::take(&mut acc.unresolved);
    for (target, export) in std::mem::take(&mut acc.reexports) {
        match symbols.iter_mut().find(|s| s.id == target) {
            Some(s) => {
                if export != target {
                    let list = s
                        .ext
                        .entry("reexported_as".into())
                        .or_insert_with(|| json!([]));
                    if let Some(a) = list.as_array_mut() {
                        a.push(json!(export));
                    }
                }
            }
            None => unresolved.push(Unresolved {
                symbol: Some(export),
                reason: format!("re-export of `{target}`, which has no documented page"),
            }),
        }
    }
    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    let mut seen = BTreeSet::new();
    for s in symbols.iter_mut() {
        if !seen.insert(s.id.clone()) {
            s.id = format!("{}#{}", s.id, format!("{:?}", s.kind).to_lowercase());
            seen.insert(s.id.clone());
        }
    }
    unresolved.sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
    unresolved.dedup_by(|a, b| a.symbol == b.symbol && a.reason == b.reason);
    Ok(Snapshot {
        schema_version: SCHEMA_VERSION,
        language: "rust".into(),
        package: krate,
        source: SourceInfo {
            tool: "rustdoc-html".into(),
            tool_version: version,
            format_version: None,
        },
        symbols,
        unresolved,
    })
}
