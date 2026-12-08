//! Entry points that read DocFX HTML input into a snapshot.

use super::convert::Conversion;
use super::parsers::docfx::page::TypePage;
use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::{Snapshot, SourceInfo, Unresolved};
use anyhow::{Result, ensure};

/// What DocFX's HTML cannot carry, noted on every snapshot.
const NOTE: &str = "DocFX HTML has no assembly version, target framework or reference list; enum \
                    member values are not rendered (ext.value_unrendered); attribute arguments \
                    are read untyped from the declaration text";

/// The generator that wrote an HTML page, which decides which reader takes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Generator {
    /// `docfx build`, whose pages carry its `docfx:` meta tags and its main `article.content`.
    Docfx,
}

impl Generator {
    /// The generator a page names, or none when the page is not a DocFX page: DocFX writes its
    /// `docfx:` meta tags and a main article with the `content` class on every page.
    pub(crate) fn of(page: &str) -> Option<Self> {
        (page.contains("property=\"docfx:") || page.contains("<article class=\"content"))
            .then_some(Self::Docfx)
    }
}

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
    let read: Vec<TypePage> = pages
        .iter()
        .filter(|p| Generator::of(p) == Some(Generator::Docfx))
        .filter_map(|p| TypePage::read(p))
        .collect();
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
