//! Entry points that read DocC HTML pages into a Swift snapshot.

use super::convert;
use super::ext;
use super::graphs;
use super::model::DocPage;
use super::node::Node;
use super::symbol_page::read_page;
use crate::adapters::InputFormat;
use crate::base::html::Page;
use crate::base::parser::LanguageParser;
use crate::model::{Snapshot, SourceInfo, Symbol};
use anyhow::{Result, ensure};
use std::iter::once;

/// The Swift implementation of the language parser contract, accepting DocC HTML pages.
pub struct SwiftParser;

impl LanguageParser for SwiftParser {
    /// Swift accepts DocC HTML only.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Html]
    }

    /// Parses one or more DocC pages into a Swift snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "swift has no {format:?} input"
        );
        adapt_html(inputs)
    }
}

/// What the rendered pages cannot say, recorded on the first symbol as `ext["html_gaps"]`.
const GAPS: &[&str] = &[
    "usr: pages carry no USRs; ids and identifiers are html keys (Module/Path/member)",
    "type references: no preciseIdentifier, so cross-module type origins are by name only",
    "access level: DocC pages document public symbols; accessLevel is inferred as public",
    "attributes: only those DocC renders (@frozen, @discardableResult); @inlinable and @_spi are \
    absent",
    "default implementations: not in the declaration or relationships (only a section link)",
    "docs: rendered prose only; markdown and code spans are flattened, parameter docs dropped",
    "deprecation message: not read; the badge alone marks a symbol unconditionally deprecated",
    "requirement-of: the Required badge only; the protocol is the parent page",
];

/// HTML input: the pages DocC writes, rendered by a browser (the DocC static site is a script
/// shell; its declarations exist only after the client renderer has run).
///
/// Each symbol page (`.topictitle` with an eyebrow such as `Instance Method`) becomes one symbol.
/// Its path comes from the breadcrumb (`a.parent` items) plus the title, so the module is the first
/// breadcrumb item. The declaration is rebuilt as fragments from the token classes of the rendered
/// `pre.source`. `Conforms To` and `Inherits From` lists become supertype relationships (resolved
/// through the page links when the target is in the input), and a `Required` badge on a protocol
/// member becomes `requirementOf`. The pages become typed symbol graphs with synthetic identifiers
/// (`html:<Module>/<path>`) that go through the shared graph conversion, so signatures, generics,
/// deprecation and relationships apply unchanged.
///
/// What HTML cannot give is recorded in `ext["html_gaps"]` on the first symbol.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let read: Vec<DocPage> = pages
        .iter()
        .filter_map(|text| {
            let page = Page::parse(text);
            read_page(Node(page.root()))
        })
        .collect();
    let graphs = graphs::build(&read)?;
    let snap = convert::build(&graphs);
    Ok(Snapshot {
        source: SourceInfo {
            tool: "docc-html".into(),
            tool_version: None,
            format_version: None,
        },
        symbols: finish(snap.symbols),
        ..snap
    })
}

/// Turns the HTML-only facts into ext entries on every symbol, and attaches the gap list to the
/// first symbol.
fn finish(symbols: Vec<Symbol>) -> Vec<Symbol> {
    symbols
        .into_iter()
        .enumerate()
        .map(|(i, sym)| {
            let sym = html_key(sym);
            match i {
                0 => with_gaps(sym),
                _ => sym,
            }
        })
        .collect()
}

/// Renames the synthetic `usr` of a symbol to `html_key`: there is no USR, so the page key stands
/// in for it.
fn html_key(sym: Symbol) -> Symbol {
    match sym.ext.get("usr") {
        Some(usr) => {
            let key = usr
                .as_str()
                .unwrap_or_default()
                .trim_start_matches("html:")
                .to_string();
            let ext = sym
                .ext
                .iter()
                .filter(|(name, _)| name.as_str() != "usr")
                .map(|(name, value)| (name.clone(), value.clone()))
                .chain(once(("html_key".to_string(), ext::text(&key))))
                .collect();
            Symbol { ext, ..sym }
        }
        None => sym,
    }
}

/// Adds the gap list to a symbol's ext entries.
fn with_gaps(sym: Symbol) -> Symbol {
    let gaps = ext::array(GAPS.iter().map(|g| ext::text(g)));
    let ext = sym
        .ext
        .iter()
        .map(|(name, value)| (name.clone(), value.clone()))
        .chain(once(("html_gaps".to_string(), gaps)))
        .collect();
    Symbol { ext, ..sym }
}
