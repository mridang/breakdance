//! Entry points that read Ruby input, either the YARD and RBS dump or YARD's HTML pages, into a snapshot.

use super::convert::snapshot_from;
use super::dump::Input;
use super::html::read;
use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::{Snapshot, Unresolved};
use anyhow::{Result, bail, ensure};
use serde_json::{Value, json};

/// The Ruby implementation of the language parser contract, accepting the JSON dump or YARD HTML pages.
pub struct RubyParser;

impl LanguageParser for RubyParser {
    /// Ruby accepts the YARD and RBS dump, and the HTML pages `yard doc` writes.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Json, InputFormat::Html]
    }

    /// Parses one JSON dump, or one or more HTML pages, into a Ruby snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "ruby has no {format:?} input"
        );
        match (format, inputs) {
            (InputFormat::Json, [one]) => adapt(one),
            (InputFormat::Json, _) => {
                bail!("ruby takes exactly one JSON input, got {}", inputs.len())
            }
            _ => adapt_html(inputs),
        }
    }
}

/// Parses a YARD and RBS JSON dump into a snapshot whose source names the YARD and RBS versions.
pub fn adapt(input: &str) -> Result<Snapshot> {
    let inp: Input = serde_json::from_str(input)?;
    match &inp.format_version {
        Some(v) if v != &json!(1) => bail!("unsupported ruby format_version {v}"),
        _ => {}
    }
    let raw: Value = serde_json::from_str(input)?;
    if raw.get("yard").is_none() && raw.get("rbs").is_none() {
        bail!("ruby input has neither `yard` nor `rbs`");
    }
    let tool = format!(
        "yard+rbs (yard {}, rbs {})",
        inp.yard_version.as_deref().unwrap_or("?"),
        inp.rbs_version.as_deref().unwrap_or("?")
    );
    snapshot_from(inp, tool, vec![])
}

/// Parses YARD's HTML pages (`yard doc`, default template) into a snapshot, noting what HTML cannot carry.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let (inp, version) = read(pages)?;
    let tool = format!("yard html (yard {})", version.as_deref().unwrap_or("?"));
    let notes = vec![
        Unresolved {
            symbol: None,
            reason: "YARD HTML carries no RBS: signatures, RBS-only types and overloads are absent, so types come from @param and @return tags".into(),
        },
        Unresolved {
            symbol: None,
            reason: "yard doc lists public members unless run with --protected --private; a member's visibility is read from its summary entry, and a member with neither a summary entry nor a heading note is unknown; YARD marks no constant visibility, so constants are read as public".into(),
        },
    ];
    snapshot_from(inp, tool, notes)
}
