//! Entry points that read Python HTML pages into a snapshot. Each page names the docs generator
//! that wrote it, and that generator's reader turns the pages into the shared model.

use super::parsers::{mkdocstrings, pdoc};
use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::Snapshot;
use anyhow::{Result, ensure};

/// The docs generator that wrote an HTML page, which decides the reader the page is given to.
/// The generator a page names is read from its markers; see [`Generator::of`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Generator {
    /// mkdocstrings-python, the generator a page with no other generator's marker is read as.
    Mkdocstrings,
    /// pdoc 15, which names itself in the generator meta tag of every module page.
    Pdoc,
}

impl Generator {
    /// The generator a page's markers name: pdoc's pages carry its generator meta tag, and any
    /// other page is read as mkdocstrings-python's.
    pub(crate) fn of(page: &str) -> Self {
        if page.contains(r#"name="generator" content="pdoc "#) {
            Self::Pdoc
        } else {
            Self::Mkdocstrings
        }
    }

    /// The generator of a set of pages: pdoc when any page names it, so a page with no marker,
    /// such as pdoc's redirect at the root, does not decide for the rest.
    pub(crate) fn of_pages(pages: &[&str]) -> Self {
        if pages.iter().any(|page| Self::of(page) == Self::Pdoc) {
            Self::Pdoc
        } else {
            Self::Mkdocstrings
        }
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

/// Parses the HTML pages of one docs generator into a snapshot. The generator is the one the pages
/// name.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    match Generator::of_pages(pages) {
        Generator::Mkdocstrings => mkdocstrings::adapt_html(pages),
        Generator::Pdoc => pdoc::adapt_html(pages),
    }
}

#[cfg(test)]
#[path = "parser.test.rs"]
mod tests;
