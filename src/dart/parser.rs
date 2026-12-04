//! Entry points that read Dart input, `dart doc` HTML pages, into a snapshot.

use super::html::dump;
use super::json::adapt_value;
use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::{Snapshot, Unresolved};
use anyhow::{Result, ensure};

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
    let (value, notes) = dump(pages)?;
    adapt_value(&value, "dartdoc-html (dart doc output)", notes)
}

/// Keeps the unresolved list type in the public signature of the HTML path.
pub type Notes = Vec<Unresolved>;
