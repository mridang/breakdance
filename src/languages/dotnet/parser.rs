//! Entry points that read DocFX HTML input into a snapshot.

use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::languages::dotnet::convert::{snapshot, type_nodes};
use crate::languages::dotnet::model::Item;
use crate::languages::dotnet::type_page;
use crate::model::{Snapshot, Unresolved};
use anyhow::{Result, bail, ensure};
use scraper::Html;

/// The DotnetParser struct implements the shared parser contract for DocFX HTML input.
pub struct DotnetParser;

impl LanguageParser for DotnetParser {
    /// DotnetParser accepts DocFX HTML pages only.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Html]
    }

    /// Parses the HTML pages into a .NET snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "dotnet has no {format:?} input"
        );
        adapt_html(inputs)
    }
}

/// Convert DocFX HTML pages (`docfx build`, one page per type under `api/`) into a [`Snapshot`].
/// Namespace pages, the table of contents and the index are skipped. Members come from the
/// sections of each type page, with parameter ids taken from the member's `data-uid`.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    if pages.is_empty() {
        bail!("no DocFX HTML input given");
    }
    let documents: Vec<Html> = pages.iter().map(|p| Html::parse_document(p)).collect();
    let parsed: Vec<Item> = documents.iter().filter_map(type_page::read).collect();
    if parsed.is_empty() {
        bail!("no DocFX type page in the HTML input; pass the api/*.html pages of docfx build");
    }
    let (types, type_unresolved) = type_nodes(&parsed);
    let unresolved: Vec<Unresolved> = type_unresolved
        .into_iter()
        .chain([Unresolved {
            symbol: None,
            reason: "DocFX HTML has no assembly version, target framework or reference list; enum \
                     member values are not rendered (ext.value_unrendered); attribute arguments \
                     are read untyped from the declaration text"
                .into(),
        }])
        .collect();
    Ok(snapshot(
        types,
        unresolved,
        ("docfx build (HTML)", "docfx-html"),
        true,
    ))
}
