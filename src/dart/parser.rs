//! Entry points that read Dart input, either the analyzer JSON dump or `dart doc` HTML pages, into a snapshot.

use super::html::dump;
use super::json::adapt_value;
use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::{Snapshot, Unresolved};
use anyhow::{Result, anyhow, bail, ensure};
use serde_json::Value;

/// The Dart implementation of the language parser contract, accepting JSON or HTML input.
pub struct DartParser;

impl LanguageParser for DartParser {
    /// Dart accepts the analyzer JSON dump and `dart doc` HTML pages.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Json, InputFormat::Html]
    }

    /// Parses one JSON dump, or one or more HTML pages, into a Dart snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "dart has no {format:?} input"
        );
        match (format, inputs) {
            (InputFormat::Json, [one]) => adapt(one),
            (InputFormat::Json, _) => bail!("dart takes exactly one input, got {}", inputs.len()),
            _ => adapt_html(inputs),
        }
    }
}

/// Converts the raw dart tool output into a [`Snapshot`].
pub fn adapt(input: &str) -> Result<Snapshot> {
    let v: Value = serde_json::from_str(input).map_err(|e| anyhow!("invalid dart JSON: {e}"))?;
    adapt_value(&v, "extractors/dart-analyzer/bin/extract.dart", Vec::new())
}

/// Converts `dart doc` HTML pages (the library page and one page per class, enum, mixin or
/// extension) into a [`Snapshot`].
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let (value, notes) = dump(pages)?;
    adapt_value(&value, "dartdoc-html (dart doc output)", notes)
}

/// Keeps the unresolved list type in the public signature of the HTML path.
pub type Notes = Vec<Unresolved>;
