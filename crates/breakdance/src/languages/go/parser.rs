//! Entry points that read Go's HTML documentation into a snapshot. Each page names the generator
//! that wrote it, and the page is read by that generator's folder under `parsers`.

use super::convert::Conversion;
use super::parsers::pkgsite::page::Package;
use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::Snapshot;
use anyhow::{Result, ensure};

/// The generator that wrote an HTML page, which decides how the page is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Generator {
    /// pkgsite, which serves the pkg.go.dev layout of package docs.
    Pkgsite,
}

impl Generator {
    /// The generator a page's markers name. pkgsite is the only generator read so far, so every
    /// page is read as its layout.
    pub(crate) fn of(_page: &str) -> Self {
        Self::Pkgsite
    }
}

/// The Go implementation of the language parser contract, accepting HTML input only.
pub struct GoParser;

impl LanguageParser for GoParser {
    /// Go accepts the HTML pages of Go's docs generators.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Html]
    }

    /// Parses one or more HTML pages into a Go snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "go has no {format:?} input"
        );
        adapt_html(inputs)
    }
}

/// Parses one or more pkg.go.dev HTML pages into a snapshot, noting what could not be read.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    ensure!(!pages.is_empty(), "no go HTML pages given");
    let pages = pages
        .iter()
        .map(|text| match Generator::of(text) {
            Generator::Pkgsite => Package::read(text),
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(Conversion::new(&pages).snapshot())
}
