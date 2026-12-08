//! One RDoc class or module page, as RDoc 8's Aliki theme writes it, read into the same namespace
//! the YARD reader builds, so one conversion serves both. The page spec names what the page shows:
//! the title and superclass from the whole page, and under `main` the description, the constants,
//! the included modules, and the attribute and method blocks, each with its signature, source and
//! aliases. A member's visibility is the section it sits in, so a page lists public and protected
//! members by default and private ones only when rdoc ran with `--visibility=private`. An attribute
//! badge gives its readers and writers, a `[W]` writer is named with its `=`, and a member's scope
//! comes from its id. Darkfish pages (RDoc 6 and 7, and RDoc 9 which removes it) are not read.

use crate::base::html::spec::{Field, PageSpec, PageValues, Read, Record, Section};
use crate::base::html::{Node, Page};
use crate::languages::ruby::doc::Docstring;
use crate::languages::ruby::parsers::yard::page::Namespace;

/// The description of a class or module: the text of its `section.description`.
const DESCRIPTION: Section = Section::new(
    "section.description",
    "docstring",
    Record::new(&[Field::itself("text", Read::With(Docstring::text))]),
);

/// A constant: its name from its `dt` id, its docstring from the `dd` after it, and whether a `dd`
/// follows it. Aliki shows no value for a constant, so none is read.
const CONSTANT: Section = Section::new(
    "section.constants-list dt",
    "constant",
    Record::new(&[
        Field::itself("id", Read::With(constant_id)),
        Field::beside("docs", "dd", Read::With(Docstring::text)),
        Field::beside("dd", "dd", Read::Exists),
    ]),
);

/// The included modules, as the definition term `Includes:` with the names the sidebar lists.
const INCLUDES: Section = Section::new(
    "#includes-section",
    "definition",
    Record::new(&[
        Field::itself("term", Read::With(includes_label)),
        Field::itself("names", Read::With(included)),
    ]),
);

/// The id a constant's `dt` names, in the `NAME-constant` form the namespace view reads: RDoc gives
/// the bare name as the id.
fn constant_id(term: Node<'_>) -> Option<String> {
    Some(format!("{}-constant", term.attr("id")?))
}

/// The label of the included-modules list, as the definition term names it.
fn includes_label(_: Node<'_>) -> Option<String> {
    Some("Includes:".to_string())
}

/// The names of the modules a class includes, joined by commas, as the sidebar links them.
fn included(section: Node<'_>) -> Option<String> {
    let names: Vec<String> = section.all("a.include").iter().map(|a| a.text()).collect();
    Some(names.join(","))
}

/// The docstring of a method or attribute block, from its `.method-description`.
const BLOCK_DOCS: Section = Section::new(
    ".method-description",
    "docstring",
    Record::new(&[Field::itself("text", Read::With(Docstring::text))]),
);

/// The RBS signature a block shows, from its `.method-type-signature`: a parameter list and return
/// type for a method, or the bare type of an attribute.
const SIGNATURE: Section = Section::new(
    ".method-type-signature",
    "signature",
    Record::new(&[Field::itself("text", Read::Text)]),
);

/// The record of a method or attribute block, read with the fields the YARD views take. Its scope
/// is read from the id, its name from the method name with `=` for a writer, its visibility and
/// access words from the section it sits in and its badge, and its source from the first comment
/// of its code block.
const BLOCK: Record = Record::new(&[
    Field::itself("scope", Read::With(scope)),
    Field::itself("name", Read::With(name)),
    Field::within("heading", ".method-heading", Read::Text),
    Field::itself("extras", Read::With(extras)),
    Field::within("aliases", ".aliases a", Read::Text).many(),
    Field::within(
        "source",
        ".method-source-code .ruby-comment",
        Read::With(source),
    ),
]);

/// The scope a block's id names: `method-c-` and `attribute-c-` ids are class members.
fn scope(block: Node<'_>) -> Option<String> {
    let id = block.attr("id")?;
    let class = id.starts_with("method-c-") || id.starts_with("attribute-c-");
    Some(if class { "class" } else { "instance" }.to_string())
}

/// The method's name, or an attribute's with `=` when its badge is `[W]`, a writer alone.
fn name(block: Node<'_>) -> Option<String> {
    let name = block.first(".method-name")?.text();
    let writer = block
        .first(".attribute-access-type")
        .is_some_and(|badge| badge.text() == "[W]");
    Some(if writer { format!("{name}=") } else { name })
}

/// The visibility word of the section a block sits in, and an attribute's access word: `readonly`
/// for `[R]`, `writeonly` for `[W]`. An attribute section names no visibility, so it is public.
fn extras(block: Node<'_>) -> Option<String> {
    let section = block
        .ancestors()
        .into_iter()
        .find(|ancestor| ancestor.has_class("method-section"));
    let header = section
        .and_then(|s| s.first("h3"))
        .map(|h| h.text().to_lowercase())
        .unwrap_or_default();
    let visibility = ["public", "protected", "private"]
        .into_iter()
        .find(|word| header.contains(*word))
        .unwrap_or("public");
    let access = match block.first(".attribute-access-type").map(|b| b.text()) {
        Some(badge) if badge == "[R]" => Some("readonly"),
        Some(badge) if badge == "[W]" => Some("writeonly"),
        _ => None,
    };
    Some(
        std::iter::once(visibility)
            .chain(access)
            .collect::<Vec<_>>()
            .join(" "),
    )
}

/// The file and line a block's first source comment names, as `File 'x.rb', line 12` writes it, so
/// the YARD block view reads it alike. A comment without a line names the file alone.
fn source(comment: Node<'_>) -> Option<String> {
    let text = comment.text();
    let rest = text.strip_prefix("# File ")?;
    Some(match rest.split_once(", line ") {
        Some((file, line)) => format!("File '{file}', line {line}"),
        None => format!("File '{rest}'"),
    })
}

/// A method block: a `.method-detail` that is not an alias entry, which the target's `Also aliased
/// as` list names instead.
const METHOD: Section = Section::new(".method-detail:not(.method-alias)", "method", BLOCK)
    .requiring("name")
    .nested(&[BLOCK_DOCS, SIGNATURE]);

/// An attribute block: a `.method-detail` in the attributes section, which is read before a method
/// so the attributes' own section wins.
const ATTRIBUTE: Section = Section::new(
    "section.attribute-method-details .method-detail",
    "attribute",
    BLOCK,
)
.requiring("name")
.nested(&[BLOCK_DOCS, SIGNATURE]);

/// The page: its version from the footer, its heading and superclass, and the content under `main`.
/// The superclass is the first link in the sidebar's ancestors tree, which lists the class's own
/// superclass first.
const PAGE: PageSpec = PageSpec::new(
    Record::new(&[
        Field::within("version", ".footer-bottom", Read::With(version)),
        Field::within("heading", "h1.page-title", Read::With(heading)),
        Field::within(
            "superclass",
            "#parent-class-section > details > ul > li",
            Read::With(superclass),
        ),
    ]),
    &[Section::new("main", "content", Record::new(&[])).nested(&[
        DESCRIPTION,
        CONSTANT,
        INCLUDES,
        ATTRIBUTE,
        METHOD,
    ])],
);

/// The RDoc version the footer names, the word after `RDoc `.
fn version(footer: Node<'_>) -> Option<String> {
    let text = footer.text();
    text.split("RDoc ")
        .nth(1)?
        .split_whitespace()
        .next()
        .map(String::from)
}

/// The `Class: Name` or `Module: Name` heading the page's title gives, which the namespace reads.
fn heading(title: Node<'_>) -> Option<String> {
    let label = match title.first(".page-title-kind")?.text().as_str() {
        "class" => "Class",
        "module" => "Module",
        _ => return None,
    };
    let name = title.first(".page-title-name")?.text();
    Some(format!("{label}: {name}"))
}

/// The superclass a sidebar ancestors entry links, or none when it links none (as `Object` does).
fn superclass(entry: Node<'_>) -> Option<String> {
    entry.child("a").map(|link| link.text())
}

/// One RDoc page as read: the RDoc version its footer names, and the class or module it documents,
/// if it documents one.
pub(crate) struct RdocPage {
    /// The RDoc version, from the footer.
    pub(crate) version: Option<String>,
    /// The class or module the page documents.
    pub(crate) namespace: Option<Namespace>,
}

impl RdocPage {
    /// Reads one page of RDoc's Aliki output.
    pub(crate) fn read(text: &str) -> Self {
        let html = Page::parse(text);
        let values: Option<PageValues> = PAGE.read(Node(html.root()));
        Self {
            version: values
                .as_ref()
                .and_then(|page| page.own.text("version"))
                .map(String::from),
            namespace: values.and_then(Namespace::of),
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "page.test.rs"]
mod tests;
