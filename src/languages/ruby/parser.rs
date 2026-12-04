//! Entry points that read Ruby input, YARD's HTML pages, into a snapshot.

use super::class_page::{class_entry, yard_version};
use super::convert::snapshot_from;
use super::model::{Input, RbSig};
use crate::adapters::InputFormat;
use crate::base::html::{Entry, Page};
use crate::base::parser::LanguageParser;
use crate::model::{Snapshot, Unresolved};
use anyhow::{Result, anyhow, bail, ensure};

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
    let inp = read_pages(pages)?;
    let tool = format!(
        "yard html (yard {})",
        inp.yard_version.as_deref().unwrap_or("?")
    );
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
    Ok(snapshot_from(inp, tool, notes))
}

/// Reads the class and module pages among the pages into one input. The YARD version is the one the
/// first page that names one was written by.
fn read_pages(pages: &[&str]) -> Result<Input> {
    if pages.is_empty() {
        bail!("no YARD HTML pages given");
    }
    let read = pages
        .iter()
        .map(|text| read_page(text))
        .collect::<Result<Vec<_>>>()?;
    let yard_version = read.iter().find_map(|(version, _)| version.clone());
    let yard: Vec<Entry<RbSig>> = read.into_iter().filter_map(|(_, object)| object).collect();
    if yard.is_empty() {
        return Err(anyhow!(
            "no YARD class or module pages among the inputs (pass the directory yard doc wrote)"
        ));
    }
    Ok(Input { yard_version, yard })
}

/// Reads one page: the YARD version its title names, and the class or module it documents, if any.
fn read_page(text: &str) -> Result<(Option<String>, Option<Entry<RbSig>>)> {
    let doc = Page::parse(text);
    Ok((yard_version(&doc)?, class_entry(&doc)?))
}
