//! Entry points that read Python HTML pages into a snapshot. Each page names the docs generator
//! that wrote it, and that generator's reader turns the pages into the shared model.

use super::parsers::mkdocstrings;
use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::Snapshot;
use anyhow::{Result, ensure};

/// The docs generator that wrote an HTML page, which decides the reader the page is given to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Generator {
    /// mkdocstrings-python, the generator a page with no other generator's marker is read as.
    Mkdocstrings,
}

impl Generator {
    /// The generator a page's markers name. Every page is read as mkdocstrings-python's for now.
    pub(crate) fn of(_page: &str) -> Self {
        Self::Mkdocstrings
    }
}

/// The Python implementation of the language parser contract, accepting the HTML pages of the
/// docs generators it knows.
pub struct PythonParser;

impl LanguageParser for PythonParser {
    /// Python accepts HTML pages only.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Html]
    }

    /// Parses one or more HTML pages into a Python snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "python has no {format:?} input"
        );
        adapt_html(inputs)
    }
}

/// Parses the HTML pages of one docs generator into a snapshot. The generator is the one the
/// first page names.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    match pages
        .first()
        .copied()
        .map_or(Generator::Mkdocstrings, Generator::of)
    {
        Generator::Mkdocstrings => mkdocstrings::adapt_html(pages),
    }
}
