//! Entry points that read pkg.go.dev HTML pages into a snapshot.

use super::convert::snapshot_from_dump;
use super::model::Dump;
use super::package_page::parse;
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
    let parsed = pages
        .iter()
        .map(|page| parse(page))
        .collect::<anyhow::Result<Vec<_>>>()?;
    let unresolved: Vec<Unresolved> = parsed
        .iter()
        .flat_map(|(pkg, warnings)| {
            warnings.iter().map(move |reason| Unresolved {
                symbol: Some(pkg.import_path.clone()),
                reason: reason.clone(),
            })
        })
        .collect();
    let packages = parsed.into_iter().map(|(pkg, _)| pkg).collect();
    let dump = Dump {
        module: String::new(),
        goos: String::new(),
        goarch: String::new(),
        tags: String::new(),
        packages,
    };
    snapshot_from_dump(dump, "godoc-html (pkg.go.dev layout)", unresolved)
}
