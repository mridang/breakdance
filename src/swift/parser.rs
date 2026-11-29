//! Entry points that read Swift input, symbol-graph JSON or DocC HTML, into a snapshot.

use super::convert::build;
use super::dump::read_graphs;
use super::html;
use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::{Snapshot, SourceInfo};
use anyhow::{Result, ensure};
use serde_json::Value;

/// The Swift implementation of the language parser contract, accepting symbol graphs or DocC HTML.
pub struct SwiftParser;

impl LanguageParser for SwiftParser {
    /// Swift accepts symbol-graph JSON and DocC HTML.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Json, InputFormat::Html]
    }

    /// Parses one or more symbol graphs, or one or more DocC pages, into a Swift snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "swift has no {format:?} input"
        );
        match (format, inputs) {
            (InputFormat::Json, [one]) => adapt(one),
            (InputFormat::Json, _) => adapt_many(inputs),
            _ => adapt_html(inputs),
        }
    }
}

/// Converts one symbol-graph file into a snapshot.
pub fn adapt(input: &str) -> Result<Snapshot> {
    adapt_many(&[input])
}

/// Merges several symbol-graph files (module graph plus extension graphs) into one snapshot.
pub fn adapt_many(inputs: &[&str]) -> Result<Snapshot> {
    let graphs = read_graphs(inputs)?;
    build(&graphs)
}

/// HTML input: the pages DocC writes, rendered by a browser (the DocC static site is a script
/// shell; its declarations exist only after the client renderer has run).
///
/// Each symbol page (`.topictitle` with an eyebrow such as `Instance Method`) becomes one symbol.
/// Its path comes from the breadcrumb (`a.parent` items) plus the title, so the module is the
/// first breadcrumb item. The declaration is rebuilt as fragments from the token classes of the
/// rendered `pre.source`. `Conforms To` and `Inherits From` lists become supertype relationships
/// (resolved through the page links when the target is in the input), and a `Required` badge on a
/// protocol member becomes `requirementOf`. The result is a symbol graph with synthetic
/// identifiers (`html:<Module>/<path>`) that goes through [`adapt_many`], so everything the JSON
/// path does (signatures, generics, deprecation, relationships) applies unchanged.
///
/// What HTML cannot give is recorded in `ext["html_gaps"]` on the first symbol.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let graphs = html::graphs(pages)?;
    let texts: Vec<String> = graphs.iter().map(Value::to_string).collect();
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    let mut snap = adapt_many(&refs)?;
    snap.source = SourceInfo {
        tool: "docc-html".into(),
        tool_version: None,
        format_version: None,
    };
    html::finish(&mut snap);
    Ok(snap)
}
