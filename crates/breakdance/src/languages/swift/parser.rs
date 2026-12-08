//! Entry points that read Swift input, DocC's rendered HTML pages, into a snapshot.

use super::convert::Conversion;
use super::parsers::docc_html::page::DocPage;
use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::Snapshot;
use anyhow::{Result, ensure};

/// What the rendered pages cannot say, recorded on the first symbol as `ext["html_gaps"]`.
const GAPS: [&str; 8] = [
    "usr: pages carry no USRs; ids and identifiers are html keys (Module/Path/member)",
    "type references: no preciseIdentifier, so cross-module type origins are by name only",
    "access level: DocC pages document public symbols; accessLevel is inferred as public",
    "attributes: only those DocC renders (@frozen, @discardableResult); @inlinable and @_spi are \
    absent",
    "default implementations: not in the declaration or relationships (only a section link)",
    "docs: rendered prose only; markdown and code spans are flattened, parameter docs dropped",
    "deprecation message: not read; the badge alone marks a symbol unconditionally deprecated",
    "requirement-of: the Required badge only; the protocol is the parent page",
];

/// The generator that wrote an input, which decides how the input is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Generator {
    /// DocC's rendered HTML pages: the static site's shell, rendered by a browser.
    DoccHtml,
}

impl Generator {
    /// The generator an input was written by. DocC's HTML is the only generator, so every page is
    /// read as its rendered HTML.
    pub(crate) fn of(_page: &str) -> Self {
        Self::DoccHtml
    }
}

/// The Swift implementation of the language parser contract, accepting DocC HTML pages.
pub struct SwiftParser;

impl LanguageParser for SwiftParser {
    /// Swift accepts DocC HTML only.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Html]
    }

    /// Parses one or more DocC pages into a Swift snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "swift has no {format:?} input"
        );
        adapt_html(inputs)
    }
}

/// Parses the pages DocC writes, as a browser renders them (the static site is a script shell
/// whose declarations exist only once its renderer has run), into a snapshot.
///
/// Each symbol page (`.topictitle` with an eyebrow such as `Instance Method`) becomes one symbol,
/// at the path its breadcrumb and title give, so the module is the first breadcrumb item. The
/// declaration is read from the token classes of `pre.source`. `Conforms To` and `Inherits From`
/// entries become supertypes, resolved through the page links when the target is in the input,
/// and a `Required` badge marks a protocol requirement. A page's key (`Module/Path/member`) stands
/// in for a USR. What HTML cannot give is recorded in `ext["html_gaps"]` on the first symbol.
pub fn adapt_html(pages: &[&str]) -> Result<Snapshot> {
    let read: Vec<DocPage> = pages
        .iter()
        .filter_map(|text| match Generator::of(text) {
            Generator::DoccHtml => DocPage::read(text),
        })
        .collect();
    ensure!(
        !read.is_empty(),
        "no DocC pages among the inputs (rendered documentation/<module>/... pages)"
    );
    Ok(Conversion::new(&read).snapshot(&GAPS))
}
