//! Entry points that read TypeScript input, TypeDoc's HTML pages, into a snapshot.

use super::convert::Conversion;
use super::parsers::typedoc::page::TsPage;
use super::parsers::typedoc::reference::Reference;
use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::Snapshot;
use anyhow::{Result, ensure};
use std::collections::HashSet;

/// The generator that wrote an HTML page, which decides how the page is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Generator {
    /// `typedoc --html`, which writes a page per declaration with `tsd-` classes.
    Typedoc,
}

impl Generator {
    /// The generator a page's markers name. TypeDoc's pages carry `tsd-` classes, a `tsd-icons`
    /// script and a TypeDoc footer. TypeDoc is the only generator TypeScript reads, so every page
    /// is read as its.
    pub(crate) fn of(_page: &str) -> Self {
        Self::Typedoc
    }
}

/// The TypeScript implementation of the language parser contract, accepting TypeDoc HTML input.
pub struct TypescriptParser;

impl LanguageParser for TypescriptParser {
    /// TypeScript accepts TypeDoc HTML pages.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Html]
    }

    /// Parses one or more TypeDoc HTML pages into a TypeScript snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "typescript has no {format:?} input"
        );
        adapt_html(inputs)
    }
}

/// Parses one or more TypeDoc HTML pages into a snapshot, failing when no declaration page is among
/// them.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let read: Vec<TsPage> = pages
        .iter()
        .filter_map(|text| match Generator::of(text) {
            Generator::Typedoc => TsPage::read(text),
        })
        .collect();
    ensure!(
        !read.is_empty(),
        "no TypeDoc declaration page found; give the directory written by `typedoc --html`"
    );
    let mut seen = HashSet::new();
    let mut references: Vec<Reference> = pages
        .iter()
        .flat_map(|text| Reference::read_all(text))
        .collect();
    references.retain(|r| seen.insert(r.clone()));
    Ok(Conversion::new(&read, &references).snapshot())
}

#[cfg(test)]
#[path = "parser.test.rs"]
mod tests;
