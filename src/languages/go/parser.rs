//! Entry points that read pkg.go.dev HTML pages into a snapshot.

use super::convert::Conversion;
use super::page::Package;
use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::Snapshot;
use anyhow::{Result, ensure};

/// The Go implementation of the language parser contract, accepting HTML input only.
pub struct GoParser;

impl LanguageParser for GoParser {
    /// Go accepts pkg.go.dev HTML.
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
        .map(|text| Package::read(text))
        .collect::<Result<Vec<_>>>()?;
    Ok(Conversion::new(&pages).snapshot())
}
