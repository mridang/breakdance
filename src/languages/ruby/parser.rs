//! Entry points that read Ruby input, YARD's HTML pages, into a snapshot.

use super::convert::snapshot_from;
use super::html::Pages;
use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::{Snapshot, Unresolved};
use anyhow::{Result, ensure};

/// The Ruby implementation of the language parser contract, accepting YARD HTML pages.
pub struct RubyParser;

impl LanguageParser for RubyParser {
    /// Ruby accepts the HTML pages `yard doc` writes.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Html]
    }

    /// Parses one or more HTML pages into a Ruby snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "ruby has no {format:?} input"
        );
        adapt_html(inputs)
    }
}

/// Parses YARD's HTML pages (`yard doc`, default template) into a snapshot, noting what HTML cannot
/// carry.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let (inp, version) = Pages::new(pages).read()?;
    let tool = format!("yard html (yard {})", version.as_deref().unwrap_or("?"));
    let notes = vec![
        Unresolved {
            symbol: None,
            reason: "YARD HTML carries no RBS: signatures, RBS-only types and overloads are \
            absent, \
            so types come from @param and @return tags"
                .into(),
        },
        Unresolved {
            symbol: None,
            reason: "yard doc lists public members unless run with --protected --private; a \
            member's visibility is read from its summary entry, and a member with neither a \
            summary entry nor a heading note is unknown; YARD marks no constant visibility, \
            so constants are read as public"
                .into(),
        },
    ];
    snapshot_from(inp, tool, notes)
}
