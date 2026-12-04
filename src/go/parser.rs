//! Entry points that read pkg.go.dev HTML pages into a snapshot.

use super::convert::snapshot_from_dump;
use super::dump::ExtractorDump;
use super::html::parse_page;
use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::{Snapshot, Unresolved};
use anyhow::ensure;

/// The Go implementation of the language parser contract, accepting HTML input only.
pub struct GoParser;

impl LanguageParser for GoParser {
    /// Go accepts pkg.go.dev HTML.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Html]
    }

    /// Parses one or more HTML pages into a Go snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> anyhow::Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "go has no {format:?} input"
        );
        adapt_html(inputs)
    }
}

/// Parses one or more pkg.go.dev HTML pages into a snapshot, recording warnings as unresolved
/// entries.
pub fn adapt_html(pages: &[&str]) -> anyhow::Result<Snapshot> {
    ensure!(!pages.is_empty(), "no go HTML pages given");
    let mut packages = Vec::new();
    let mut unresolved = Vec::new();
    for page in pages {
        let (pkg, warnings) = parse_page(page)?;
        unresolved.extend(warnings.into_iter().map(|reason| Unresolved {
            symbol: Some(pkg.import_path.clone()),
            reason,
        }));
        packages.push(pkg);
    }
    let dump = ExtractorDump {
        module: String::new(),
        goos: String::new(),
        goarch: String::new(),
        tags: String::new(),
        packages,
    };
    snapshot_from_dump(dump, "godoc-html (pkg.go.dev layout)", unresolved)
}
