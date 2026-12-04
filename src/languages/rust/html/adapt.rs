//! Converts the rustdoc pages of one crate into a snapshot: reads every page, follows the
//! re-exports to the items they name, and sorts the symbols by id.

use super::dialect::RustDialect;
use super::draft::Draft;
use super::rust_sig::RustSig;
use crate::base::html::{Entry, Page as Doc, Reader};
use crate::model::{SCHEMA_VERSION, Snapshot, SourceInfo, Symbol, Unresolved};
use anyhow::{Context, Result, bail};
use std::collections::BTreeSet;

/// Converts the rustdoc HTML pages of one crate into a snapshot; see `parser::adapt_html`.
pub(crate) fn adapt(pages: &[&str]) -> Result<Snapshot> {
    let reader = Reader {
        dialect: RustDialect,
    };
    let mut parsed: Vec<Entry<RustSig>> = vec![];
    for p in pages {
        parsed.extend(reader.objects(&Doc::parse(p))?);
    }
    if parsed.is_empty() {
        bail!("rust: no rustdoc HTML pages in the input (pass the .html files `cargo doc` writes)");
    }
    let root = parsed
        .iter()
        .find(|p| p.sig.notes.crate_root)
        .context("rust: no crate root page (index.html) among the pages")?;
    let krate = root.path.clone();
    let version = root.sig.notes.version.clone();
    let mut drafts: Vec<Draft> = vec![];
    let mut unresolved: Vec<Unresolved> = vec![];
    let mut reexports: Vec<(String, String)> = vec![];
    for mut p in parsed {
        let notes = std::mem::take(&mut p.sig.notes);
        unresolved.extend(notes.gaps);
        reexports.extend(notes.reexports);
        drafts.extend(Draft::of_entry(p));
    }
    for (target, export) in reexports {
        match drafts.iter_mut().find(|d| d.symbol.id == target) {
            Some(d) => {
                if export != target {
                    d.extras.reexported_as.push(export);
                }
            }
            None => unresolved.push(Unresolved {
                symbol: Some(export),
                reason: format!("re-export of `{target}`, which has no documented page"),
            }),
        }
    }
    let mut symbols: Vec<Symbol> = drafts.into_iter().map(Draft::finish).collect();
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
