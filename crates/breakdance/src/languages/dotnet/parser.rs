//! Entry points that read DocFX HTML input into a snapshot.

use super::convert::Conversion;
use super::page::TypePage;
use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::{Snapshot, SourceInfo, Unresolved};
use anyhow::{Result, ensure};

/// What DocFX's HTML cannot carry, noted on every snapshot.
const NOTE: &str = "DocFX HTML has no assembly version, target framework or reference list; enum \
                    member values are not rendered (ext.value_unrendered); attribute arguments \
                    are read untyped from the declaration text";

/// The .NET implementation of the language parser contract, accepting DocFX HTML pages.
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

/// Converts DocFX HTML pages (`docfx build`, one page per type under `api/`) into a snapshot.
/// Namespace pages, the table of contents and the index are skipped.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    ensure!(!pages.is_empty(), "no DocFX HTML input given");
    let read: Vec<TypePage> = pages.iter().filter_map(|p| TypePage::read(p)).collect();
    ensure!(
        !read.is_empty(),
        "no DocFX type page in the HTML input; pass the api/*.html pages of docfx build"
    );
    let source = SourceInfo {
        tool: "docfx build (HTML)".into(),
        tool_version: None,
        format_version: Some("docfx-html".into()),
    };
    let note = Unresolved {
        symbol: None,
        reason: NOTE.into(),
    };
    Ok(Conversion::new(&read).snapshot(source, note))
}
