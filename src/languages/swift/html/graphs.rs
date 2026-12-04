//! The module graphs of the input pages: one graph per module, with the symbols and relationships
//! its pages document.

use super::dialect::SwiftDialect;
use super::page_symbol::PageSymbol;
use super::swift_sig::SwiftSig;
use crate::base::html::{Entry, Page, Reader};
use crate::languages::swift::dump::{Graph, Meta, ModuleInfo, Rel, Sym, Ver};
use anyhow::{Result, bail};
use std::collections::{BTreeMap, BTreeSet};

/// Builds the graphs of a set of DocC pages.
pub(crate) struct Graphs;

impl Graphs {
    /// The module graphs of the pages, in module-name order. Links between pages resolve to the
    /// page they name, and a module with no public API renders only its module page, which gives
    /// an empty graph rather than an error.
    pub(crate) fn build(pages: &[&str]) -> Result<Vec<Graph>> {
        let reader = Reader {
            dialect: SwiftDialect,
        };
        let mut parsed: Vec<Entry<SwiftSig>> = Vec::new();
        for text in pages {
            parsed.extend(reader.objects(&Page::parse(text))?);
        }
        if parsed.is_empty() {
            bail!("no DocC pages among the inputs (rendered documentation/<module>/... pages)");
        }
        let entries: Vec<PageSymbol> = parsed.iter().map(PageSymbol::new).collect();
        let mut by_url: BTreeMap<String, String> = BTreeMap::new();
        let mut keys: BTreeMap<String, &PageSymbol> = BTreeMap::new();
        for p in &entries {
            by_url.entry(p.url().to_string()).or_insert_with(|| p.key());
            keys.entry(p.key()).or_insert(p);
        }
        let symbol_keys: BTreeSet<String> = keys
            .iter()
            .filter(|(_, p)| !p.is_module())
            .map(|(k, _)| k.clone())
            .collect();
        let mut per_module: BTreeMap<String, (Vec<Sym>, Vec<Rel>)> = BTreeMap::new();
        for p in entries.iter().filter(|p| p.is_module()) {
            per_module.entry(p.module()).or_default();
        }
        for p in keys.values().filter(|p| !p.is_module()) {
            let rels = p.relations(&by_url, &symbol_keys);
            let entry = per_module.entry(p.module()).or_default();
            entry.0.push(p.sym());
            entry.1.extend(rels);
        }
        Ok(per_module
            .into_iter()
            .map(|(module, (symbols, relationships))| Graph {
                metadata: Some(Meta {
                    format_version: Some(Ver {
                        major: 0,
                        minor: 6,
                        patch: 0,
                    }),
                    generator: Some("docc-html".into()),
                }),
                module: ModuleInfo { name: module },
                symbols,
                relationships,
            })
            .collect())
    }
}
