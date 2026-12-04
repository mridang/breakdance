//! Entry points that read Ruby input, YARD's HTML pages, into a snapshot.

use super::convert::Conversion;
use super::page::{Namespace, YardPage};
use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::{Snapshot, SourceInfo, Unresolved};
use anyhow::{Result, ensure};

/// What YARD's HTML cannot carry, noted on every snapshot.
const NOTES: [&str; 2] = [
    "YARD HTML carries no RBS: signatures, RBS-only types and overloads are absent, so types \
     come from @param and @return tags",
    "yard doc lists public members unless run with --protected --private; a member's visibility \
     is read from its summary entry, and a member with neither a summary entry nor a heading note \
     is unknown; YARD marks no constant visibility, so constants are read as public",
];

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

/// Parses YARD's HTML pages (`yard doc`, default template) into a snapshot, noting what HTML
/// cannot carry. The YARD version is the one the first page that names one was written by.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    ensure!(!pages.is_empty(), "no YARD HTML pages given");
    let read: Vec<YardPage> = pages.iter().map(|text| YardPage::read(text)).collect();
    let version = read.iter().find_map(|page| page.version.clone());
    let namespaces: Vec<Namespace> = read.into_iter().filter_map(|page| page.namespace).collect();
    ensure!(
        !namespaces.is_empty(),
        "no YARD class or module pages among the inputs (pass the directory yard doc wrote)"
    );
    let source = SourceInfo {
        tool: format!("yard html (yard {})", version.as_deref().unwrap_or("?")),
        tool_version: version,
        format_version: Some("1".into()),
    };
    let notes = NOTES.map(|reason| Unresolved {
        symbol: None,
        reason: reason.into(),
    });
    Ok(Conversion::new(&namespaces).snapshot(source, notes.into()))
}
