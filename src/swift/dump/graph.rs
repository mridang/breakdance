//! One symbol graph file: its header, its symbols and its relationships, read from the JSON text.

use super::relationship::Rel;
use super::symbol::Sym;
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde_json::{Value, json};

/// One decoded symbol graph, with the header and the raw records it was read from.
#[derive(Deserialize)]
pub(crate) struct Graph {
    /// The format and generator the tool reported.
    pub(crate) metadata: Option<Meta>,
    /// The module the graph describes.
    pub(crate) module: ModuleInfo,
    /// The symbols of the graph.
    pub(crate) symbols: Vec<Sym>,
    /// The relationships between the symbols.
    #[serde(default)]
    pub(crate) relationships: Vec<Rel>,
    /// `metadata` and `module` as written, for `ext["swift_graphs"]`.
    #[serde(skip)]
    pub(crate) raw_head: Value,
}

/// The header of a symbol graph: the format version and the generator.
#[derive(Deserialize)]
pub(crate) struct Meta {
    /// The format version of the graph file.
    #[serde(default, rename = "formatVersion")]
    pub(crate) format_version: Option<Ver>,
    /// The tool that wrote the graph.
    #[serde(default)]
    pub(crate) generator: Option<String>,
}

/// A semantic version as the graph writes it.
#[derive(Deserialize)]
pub(crate) struct Ver {
    /// The major part.
    #[serde(default)]
    pub(crate) major: u64,
    /// The minor part.
    #[serde(default)]
    pub(crate) minor: u64,
    /// The patch part.
    #[serde(default)]
    pub(crate) patch: u64,
}

/// The module a graph describes.
#[derive(Deserialize)]
pub(crate) struct ModuleInfo {
    /// The module name.
    pub(crate) name: String,
}

/// Decodes every symbol graph given, keeping the raw records next to the typed ones.
///
/// Fails when no input is given, when an input is not a symbol graph, or when a graph has a
/// format major version other than 0.
pub(crate) fn read_graphs(inputs: &[&str]) -> Result<Vec<Graph>> {
    if inputs.is_empty() {
        bail!("no swift symbol graph input given");
    }
    let mut graphs = Vec::new();
    for (i, text) in inputs.iter().enumerate() {
        let raw: Value = serde_json::from_str(text)
            .with_context(|| format!("invalid swift symbol graph (input {i})"))?;
        let mut g: Graph = serde_json::from_value(raw.clone())
            .with_context(|| format!("invalid swift symbol graph (input {i})"))?;
        for (n, sym) in g.symbols.iter_mut().enumerate() {
            sym.raw = raw["symbols"][n].clone();
        }
        for (n, rel) in g.relationships.iter_mut().enumerate() {
            rel.raw = raw["relationships"][n].clone();
        }
        g.raw_head = json!({"metadata": raw["metadata"], "module": raw["module"]});
        if let Some(v) = g.metadata.as_ref().and_then(|m| m.format_version.as_ref())
            && v.major != 0
        {
            bail!("unsupported symbol graph format major version {}", v.major);
        }
        graphs.push(g);
    }
    Ok(graphs)
}
