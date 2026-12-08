//! Entry points that read Swift input into a snapshot: DocC's rendered HTML pages, or the render JSON
//! its archive keeps. Each input is read by the generator it names.

use super::convert::Conversion;
use super::model::DocPage;
use super::parsers::{docc_archive, docc_html};
use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::Snapshot;
use anyhow::{Result, ensure};

/// What the rendered HTML cannot say, recorded on the first symbol as `ext["html_gaps"]`.
const HTML_GAPS: [&str; 8] = [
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

/// What the render JSON cannot say, recorded on the first symbol as `ext["html_gaps"]`.
const ARCHIVE_GAPS: [&str; 8] = [
    "usr: the externalID is not read; ids and identifiers are the page keys (Module/Path/member)",
    "type references: preciseIdentifier is not read, so cross-module type origins are by name only",
    "access level: DocC archives document public symbols; accessLevel is inferred as public",
    "attributes: only those DocC keeps in the declaration tokens",
    "default implementations: not in the relationships (only conformances and inheritances are read)",
    "docs: prose flattened; markdown is lost, parameter docs and lists are dropped",
    "deprecation message: not read; a platform's deprecated flag marks the symbol unconditionally \
    deprecated",
    "source link: the render JSON has none, so a top-level symbol has no location",
];

/// The generator that wrote an input, which decides how the input is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Generator {
    /// DocC's rendered HTML pages, as a browser shows them.
    DoccHtml,
    /// DocC's archive: the render JSON of each page under `data/documentation`.
    DoccArchive,
}

impl Generator {
    /// The generator an input was written by: a DocC render JSON document is the archive's, and any
    /// other input is read as DocC's rendered HTML.
    pub(crate) fn of(input: &str) -> Self {
        if docc_archive::page::is_render(input) {
            Self::DoccArchive
        } else {
            Self::DoccHtml
        }
    }

    /// The page an input holds, or none for an input that documents no symbol and no module.
    pub(crate) fn read(self, input: &str) -> Option<DocPage> {
        match self {
            Self::DoccHtml => docc_html::page::read(input),
            Self::DoccArchive => docc_archive::page::read(input),
        }
    }

    /// The tool name the snapshot's source records.
    pub(crate) fn tool(self) -> &'static str {
        match self {
            Self::DoccHtml => "docc-html",
            Self::DoccArchive => "docc-archive",
        }
    }

    /// The scheme of the keys the records carry: the generator's own page key.
    pub(crate) fn scheme(self) -> &'static str {
        match self {
            Self::DoccHtml => "html",
            Self::DoccArchive => "json",
        }
    }

    /// What the generator's output cannot say.
    pub(crate) fn gaps(self) -> &'static [&'static str] {
        match self {
            Self::DoccHtml => &HTML_GAPS,
            Self::DoccArchive => &ARCHIVE_GAPS,
        }
    }
}

/// The Swift implementation of the language parser contract, accepting DocC HTML pages and the
/// render JSON of DocC's archive.
pub struct SwiftParser;

impl LanguageParser for SwiftParser {
    /// Swift accepts DocC's HTML pages and its archive's render JSON.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Html, InputFormat::Json]
    }

    /// Parses one or more DocC inputs into a Swift snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "swift has no {format:?} input"
        );
        adapt(inputs)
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
    adapt(pages)
}

/// Parses DocC's archive render JSON, one document per page under `data/documentation`, into a
/// Swift snapshot. The symbols, their declarations and their relationships are read as
/// [`adapt_html`] reads the rendered pages, and what the render JSON cannot say is recorded in
/// `ext["html_gaps"]` on the first symbol.
pub fn adapt_json(documents: &[&str]) -> Result<Snapshot> {
    adapt(documents)
}

/// Reads each input by its generator into one snapshot. Inputs that document nothing, such as a
/// search index or a shell page, are skipped; a snapshot cannot mix the rendered HTML with the
/// render JSON of the same documentation.
fn adapt(inputs: &[&str]) -> Result<Snapshot> {
    let read: Vec<(Generator, DocPage)> = inputs
        .iter()
        .filter_map(|text| {
            let generator = Generator::of(text);
            generator.read(text).map(|page| (generator, page))
        })
        .collect();
    ensure!(
        !read.is_empty(),
        "no DocC pages among the inputs (rendered documentation/<module>/... pages, or \
        data/documentation/**/*.json render JSON)"
    );
    let generator = read[0].0;
    ensure!(
        read.iter().all(|(g, _)| *g == generator),
        "DocC's rendered HTML and its archive render JSON cannot be read into one snapshot"
    );
    let pages: Vec<DocPage> = read.into_iter().map(|(_, page)| page).collect();
    Ok(Conversion::new(&pages, generator).snapshot(generator.gaps()))
}
