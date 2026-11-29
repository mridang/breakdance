//! Entry points that read DocFX JSON or HTML input into a snapshot.

use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::dotnet::build::build;
use crate::dotnet::html::nodes::nodes;
use crate::dotnet::html::page::page;
use crate::dotnet::html::types::Page;
use crate::dotnet::raw::node::Node;
use crate::model::*;
use anyhow::{Context, Result, bail, ensure};

/// The DotnetParser struct implements the shared parser contract for DocFX JSON and HTML input.
pub struct DotnetParser;

impl LanguageParser for DotnetParser {
    /// DotnetParser accepts DocFX raw model JSON and DocFX HTML pages.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Json, InputFormat::Html]
    }

    /// Parses the raw model files or the HTML pages into a .NET snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "dotnet has no {format:?} input"
        );
        match format {
            InputFormat::Html => adapt_html(inputs),
            _ => adapt_many(inputs),
        }
    }
}

/// Convert the DocFX raw model files of one run into a [`Snapshot`].
pub fn adapt_many(inputs: &[&str]) -> Result<Snapshot> {
    if inputs.is_empty() {
        bail!("no DocFX raw model input given");
    }
    let mut types: Vec<Node> = vec![];
    let mut unresolved = vec![];
    for (i, text) in inputs.iter().enumerate() {
        let node: Node = serde_json::from_str(text)
            .with_context(|| format!("invalid DocFX raw model JSON (input {i})"))?;
        match node.kind.as_str() {
            "class" | "struct" | "interface" | "enum" | "delegate" => types.push(node),
            "namespace" | "" => {}
            other => unresolved.push(Unresolved {
                symbol: Some(node.uid.clone()),
                reason: format!("unknown DocFX type kind {other:?}, skipped"),
            }),
        }
    }
    if types.is_empty() {
        bail!("no types in the DocFX raw model input");
    }
    unresolved.push(Unresolved {
        symbol: None,
        reason: "DocFX raw model has no assembly version, target framework or reference list"
            .into(),
    });
    build(
        types,
        unresolved,
        ("docfx (exportRawModel)", "docfx-raw-model"),
        false,
    )
}

/// Convert DocFX HTML pages (`docfx build`, one page per type under `api/`) into a [`Snapshot`].
/// Namespace pages, the table of contents and the index are skipped. Members come from the
/// sections of each type page, with parameter ids taken from the member's `data-uid`.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    if pages.is_empty() {
        bail!("no DocFX HTML input given");
    }
    let parsed: Vec<Page> = pages.iter().filter_map(|p| page(p)).collect();
    if parsed.is_empty() {
        bail!("no DocFX type page in the HTML input; pass the api/*.html pages of docfx build");
    }
    let (types, mut unresolved) = nodes(&parsed);
    unresolved.push(Unresolved {
        symbol: None,
        reason: "DocFX HTML has no assembly version, target framework or reference list; enum \
                 member values are not rendered (ext.value_unrendered); attribute arguments \
                 are read untyped from the declaration text"
            .into(),
    });
    build(
        types,
        unresolved,
        ("docfx build (HTML)", "docfx-html"),
        true,
    )
}
