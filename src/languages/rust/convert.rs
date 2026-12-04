//! Converts the rustdoc pages of one crate into a snapshot: reads every page, follows the
//! re-exports to the items they name, and sorts the symbols by id.

use super::model::{Draft, Extras, Found, RustSig};
use super::page::objects;
use crate::base::html::{Entry, Page as Doc};
use crate::model::{SCHEMA_VERSION, Snapshot, SourceInfo, Symbol, Unresolved};
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;

/// Converts the rustdoc HTML pages of one crate into a snapshot; see `parser::adapt_html`.
pub(crate) fn adapt(pages: &[&str]) -> Result<Snapshot> {
    let parsed: Vec<Entry<RustSig>> = pages.iter().flat_map(|p| objects(&Doc::parse(p))).collect();
    if parsed.is_empty() {
        bail!("rust: no rustdoc HTML pages in the input (pass the .html files `cargo doc` writes)");
    }
    let root = parsed
        .iter()
        .find(|p| p.sig.notes.crate_root)
        .context("rust: no crate root page (index.html) among the pages")?;
    let krate = root.path.clone();
    let version = root.sig.notes.version.clone();
    let Found {
        members: drafts,
        gaps,
        reexports,
    } = Found::concat(parsed.into_iter().map(page_found).collect());

    let links: Vec<(String, String, Option<usize>)> = reexports
        .into_iter()
        .map(|(target, export)| {
            let at = drafts.iter().position(|d| d.symbol.id == target);
            (target, export, at)
        })
        .collect();
    let missing = links
        .iter()
        .filter(|(_, _, at)| at.is_none())
        .map(|(target, export, _)| Unresolved {
            symbol: Some(export.clone()),
            reason: format!("re-export of `{target}`, which has no documented page"),
        });
    let attached: Vec<(usize, String)> = links
        .iter()
        .filter_map(|(target, export, at)| {
            at.filter(|_| export != target).map(|i| (i, export.clone()))
        })
        .collect();
    let drafts: Vec<Draft> = drafts
        .into_iter()
        .enumerate()
        .map(|(i, d)| {
            let added = attached
                .iter()
                .filter(|(j, _)| *j == i)
                .map(|(_, export)| export.clone());
            Draft {
                extras: Extras {
                    reexported_as: d
                        .extras
                        .reexported_as
                        .iter()
                        .cloned()
                        .chain(added)
                        .collect(),
                    ..d.extras
                },
                ..d
            }
        })
        .collect();

    let symbols: Vec<Symbol> = drafts.into_iter().map(finish).collect();
    let symbols: Vec<Symbol> = symbols
        .into_iter()
        .enumerate()
        .map(|(i, s)| ((s.id.clone(), i), s))
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .collect();
    let ids = suffixed_ids(&symbols);
    let symbols: Vec<Symbol> = ids
        .into_iter()
        .zip(symbols)
        .map(|(id, s)| Symbol { id, ..s })
        .collect();
    let unresolved: Vec<Unresolved> = gaps
        .into_iter()
        .chain(missing)
        .map(|u| ((u.symbol.clone(), u.reason.clone()), u))
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .collect();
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

/// What one page yields: its drafts in the order they are listed, and its gaps and re-exports. A
/// module's members come before the module itself, every other object's own draft comes first.
fn page_found(entry: Entry<RustSig>) -> Found {
    let Entry {
        kind,
        sig: RustSig { draft, notes },
        members,
        ..
    } = entry;
    let rest = members.into_iter().filter_map(|m| m.sig.draft);
    let drafts: Vec<Draft> = if kind == "mod" {
        rest.chain(draft).collect()
    } else {
        draft.into_iter().chain(rest).collect()
    };
    Found {
        members: drafts,
        gaps: notes.gaps,
        reexports: notes.reexports,
    }
}

/// The id each symbol keeps, given the symbols in id order. The first symbol of an id keeps it;
/// each later one with the same id gets `#` and its kind after it. Equal ids are adjacent in id
/// order, so the position within the run of equal ids decides, and no set of ids seen so far is
/// needed. The two can differ only when a suffixed id equals another symbol's own id, which takes
/// a raw identifier such as `r#struct` beside a duplicate of the name before it.
fn suffixed_ids(symbols: &[Symbol]) -> Vec<String> {
    symbols
        .chunk_by(|a, b| a.id == b.id)
        .flat_map(|run| {
            run.iter().enumerate().map(|(n, s)| {
                if n == 0 {
                    s.id.clone()
                } else {
                    format!("{}#{}", s.id, format!("{:?}", s.kind).to_lowercase())
                }
            })
        })
        .collect()
}

/// The finished symbol, with the extras built into its `ext` map.
fn finish(draft: Draft) -> Symbol {
    Symbol {
        ext: draft.extras.ext(),
        ..draft.symbol
    }
}

#[cfg(test)]
#[path = "convert.test.rs"]
mod tests;
