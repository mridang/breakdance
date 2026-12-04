//! Entry points that read DocFX HTML input into a snapshot.

use crate::adapters::InputFormat;
use crate::base::html::{Page, Reader};
use crate::base::parser::LanguageParser;
use crate::languages::dotnet::build::build;
use crate::languages::dotnet::html::dialect::Docfx;
use crate::languages::dotnet::html::sig::Item;
use crate::languages::dotnet::html::type_nodes::TypeNodes;
use crate::model::*;
use anyhow::{Result, bail, ensure};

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
    let reader = Reader { dialect: Docfx };
    let mut parsed: Vec<Item> = vec![];
    for p in pages {
        parsed.extend(reader.objects(&Page::parse(p))?);
    }
    if parsed.is_empty() {
        bail!("no DocFX type page in the HTML input; pass the api/*.html pages of docfx build");
    }
    let (types, mut unresolved) = TypeNodes::new(&parsed).convert();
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
