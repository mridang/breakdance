//! Entry points that read Dart input, `dart doc` HTML pages, into a snapshot.

use super::convert::Conversion;
use super::parsers::dartdoc::site::Site;
use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::Snapshot;
use anyhow::{Result, ensure};

/// The generator that wrote an HTML page, which decides how the page is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Generator {
    /// `dart doc`, which is dartdoc and writes a page per library and per declaration.
    Dartdoc,
}

impl Generator {
    /// The generator a page's markers name. dartdoc's pages carry a `dartdoc-main-content` region
    /// and `dartdoc-sidebar` regions. dartdoc is the only generator Dart reads, so every page is
    /// read as its.
    pub(crate) fn of(_page: &str) -> Self {
        Self::Dartdoc
    }
}

/// The Dart implementation of the language parser contract, accepting HTML input.
pub struct DartParser;

impl LanguageParser for DartParser {
    /// Dart accepts `dart doc` HTML pages.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Html]
    }

    /// Parses one or more HTML pages into a Dart snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "dart has no {format:?} input"
        );
        adapt_html(inputs)
    }
}

/// Converts `dart doc` HTML pages (the library page and one page per class, enum, mixin or
/// extension) into a [`Snapshot`].
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let site = Site::read(pages)?;
    Ok(Conversion::new(&site).snapshot())
}
