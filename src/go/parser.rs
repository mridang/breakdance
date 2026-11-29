//! Entry points that read Go input, either extractor JSON or pkg.go.dev HTML, into a snapshot.

use super::convert::snapshot_from_dump;
use super::dump::ExtractorDump;
use super::html::parse_page;
use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::{Snapshot, Unresolved};
use anyhow::{Context, bail, ensure};

/// The Go implementation of the language parser contract, accepting JSON or HTML input.
pub struct GoParser;

impl LanguageParser for GoParser {
    /// Go accepts extractor JSON and pkg.go.dev HTML.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Json, InputFormat::Html]
    }

    /// Parses one JSON dump, or one or more HTML pages, into a Go snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> anyhow::Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "go has no {format:?} input"
        );
        match (format, inputs) {
            (InputFormat::Json, [one]) => adapt(one),
            (InputFormat::Json, _) => {
                bail!("go takes exactly one JSON input, got {}", inputs.len())
            }
            _ => adapt_html(inputs),
        }
    }
}

/// Parses an extractor JSON dump into a snapshot tagged with the Go toolchain as its source.
pub fn adapt(input: &str) -> anyhow::Result<Snapshot> {
    let dump: ExtractorDump = serde_json::from_str(input).context("invalid go extractor JSON")?;
    snapshot_from_dump(
        dump,
        "go/packages+go/types+go/doc (extractors/go)",
        Vec::new(),
    )
}

/// Parses one or more pkg.go.dev HTML pages into a snapshot, recording warnings as unresolved entries.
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
