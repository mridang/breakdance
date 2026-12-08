//! Entry points that read Ruby input, the HTML pages of `yard doc` or of RDoc's Aliki theme, into a
//! snapshot. Each page names the generator that wrote it, so a directory of either is read with the
//! matching reader.

use super::convert::Conversion;
use super::model::Namespace;
use super::parsers::rdoc::page::RdocPage;
use super::parsers::yard::page::YardPage;
use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::{Snapshot, SourceInfo, Unresolved};
use anyhow::{Result, ensure};

/// What YARD's HTML cannot carry, noted on every YARD snapshot.
const YARD_NOTES: [&str; 2] = [
    "YARD HTML carries no RBS: signatures, RBS-only types and overloads are absent, so types \
     come from @param and @return tags",
    "yard doc lists public members unless run with --protected --private; a member's visibility \
     is read from its summary entry, and a member with neither a summary entry nor a heading note \
     is unknown; YARD marks no constant visibility, so constants are read as public",
];

/// What RDoc's HTML cannot carry, noted on every RDoc snapshot.
const RDOC_NOTES: [&str; 3] = [
    "RDoc HTML shows the first overload of each method's RBS signature, so other overloads are \
     absent; attribute types come from the badge's RBS type",
    "rdoc lists public and protected members unless run with --visibility=private, so private \
     members are absent by default; RDoc marks no constant visibility, so constants are read as \
     public",
    "RDoc HTML shows no constant values, no class declarations and no line for a class, so a \
     constant's value is compared only when both sides carry one, and a class's file is derived \
     from its name",
];

/// The generator that wrote an HTML page, which decides how the page is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Generator {
    /// `yard doc`, with its default template.
    Yard,
    /// RDoc 8 with its Aliki theme, which every RDoc page links through `rdoc_rel_prefix`.
    Rdoc,
}

impl Generator {
    /// The generator a page's markers name: RDoc's pages carry its `rdoc_rel_prefix` script, and
    /// any other page is read as YARD's.
    pub(crate) fn of(page: &str) -> Self {
        if page.contains("rdoc_rel_prefix") {
            Self::Rdoc
        } else {
            Self::Yard
        }
    }

    /// The tool's name as the snapshot's source names it.
    fn tool(self) -> &'static str {
        match self {
            Self::Yard => "yard",
            Self::Rdoc => "rdoc",
        }
    }
}

/// The Ruby implementation of the language parser contract, accepting YARD and RDoc HTML pages.
pub struct RubyParser;

impl LanguageParser for RubyParser {
    /// Ruby accepts the HTML pages `yard doc` and `rdoc` write.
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

/// One page as read by the reader its generator names: the generator, the version it names, and
/// the class or module it documents, if any.
struct Generated {
    /// The generator that wrote the page.
    generator: Generator,
    /// The generator's version as the page names it.
    version: Option<String>,
    /// The class or module the page documents.
    namespace: Option<Namespace>,
}

impl Generated {
    /// Reads one page with the reader its generator names.
    fn of(text: &str) -> Self {
        match Generator::of(text) {
            Generator::Yard => {
                let page = YardPage::read(text);
                Self {
                    generator: Generator::Yard,
                    version: page.version,
                    namespace: page.namespace,
                }
            }
            Generator::Rdoc => {
                let page = RdocPage::read(text);
                Self {
                    generator: Generator::Rdoc,
                    version: page.version,
                    namespace: page.namespace,
                }
            }
        }
    }
}

/// Parses the HTML pages of `yard doc` (default template) or RDoc (Aliki theme) into a snapshot,
/// noting what the HTML cannot carry. The generator and version are those of the first page that
/// names a version.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    ensure!(!pages.is_empty(), "no Ruby HTML pages given");
    let read: Vec<Generated> = pages.iter().map(|text| Generated::of(text)).collect();
    let named = read.iter().find(|page| page.version.is_some());
    let generator = named.map_or(Generator::Yard, |page| page.generator);
    let version = named.and_then(|page| page.version.clone());
    let namespaces: Vec<Namespace> = read.into_iter().filter_map(|page| page.namespace).collect();
    ensure!(
        !namespaces.is_empty(),
        "no YARD or RDoc class or module pages among the inputs (pass the directory yard doc or \
         rdoc wrote; RDoc needs its Aliki theme, which is the default)"
    );
    let tool = generator.tool();
    let source = SourceInfo {
        tool: format!("{tool} html ({tool} {})", version.as_deref().unwrap_or("?")),
        tool_version: version,
        format_version: Some("1".into()),
    };
    let reasons = match generator {
        Generator::Yard => YARD_NOTES.as_slice(),
        Generator::Rdoc => RDOC_NOTES.as_slice(),
    };
    let notes = reasons.iter().map(|reason| Unresolved {
        symbol: None,
        reason: (*reason).into(),
    });
    Ok(Conversion::new(&namespaces).snapshot(generator, source, notes.collect()))
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "parser.test.rs"]
mod tests;
