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
use crate::languages::ruby::model::Namespace;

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

/// The id a constant's `dt` names, in the `NAME-constant` form the namespace view reads: RDoc gives
/// the bare name as the id.
fn constant_id(term: Node<'_>) -> Option<String> {
    Some(format!("{}-constant", term.attr("id")?))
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
    Field::itself("heading", Read::With(heading_text)),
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

/// The method's name, or an attribute's with `=` when its badge is `[W]`, a writer alone. A method
/// whose doc comment has a `call-seq` shows the call-seq lines in place of its name, so its name
/// comes from the block's id, which RDoc builds from the name.
fn name(block: Node<'_>) -> Option<String> {
    let name = match block.first(".method-name") {
        Some(shown) => shown.text(),
        None => id_name(block)?,
    };
    let writer = block
        .first(".attribute-access-type")
        .is_some_and(|badge| badge.text() == "[W]");
    Some(if writer { format!("{name}=") } else { name })
}

/// The name a block's id gives: the id without its `method-i-`, `method-c-`, `attribute-i-` or
/// `attribute-c-` prefix, with RDoc's escaping undone. RDoc writes each byte of the name that is not
/// a letter, digit, `_`, `.` or `*` as `-` and its two hex digits (`valid?` is `valid-3F`), and cuts
/// a leading `-`, so `==` is `3D-3D`. An id that starts with two hex digits is read as that escape
/// only when they give an ASCII symbol, since no method name starts with a digit.
fn id_name(block: Node<'_>) -> Option<String> {
    let id = block.attr("id")?;
    let escaped = ["method-i-", "method-c-", "attribute-i-", "attribute-c-"]
        .into_iter()
        .find_map(|prefix| id.strip_prefix(prefix))?;
    let hex = |at: usize| u8::from_str_radix(escaped.get(at..at + 2)?, 16).ok();
    let leading = hex(0)
        .filter(|byte| byte.is_ascii_punctuation() && *byte != b'_' && *byte != b'.')
        .filter(|_| matches!(escaped.as_bytes().get(2), None | Some(b'-')));
    let (mut bytes, mut at) = match leading {
        Some(byte) => (vec![byte], 2),
        None => (vec![], 0),
    };
    let raw = escaped.as_bytes();
    while at < raw.len() {
        match (raw[at], hex(at + 1)) {
            (b'-', Some(byte)) => {
                bytes.push(byte);
                at += 3;
            }
            (byte, _) => {
                bytes.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8(bytes)
        .ok()
        .filter(|name| !name.is_empty())
}

/// The heading a block reads its parameters from. A method that shows its name has the heading's
/// text. One that shows `call-seq` lines has prose there, so its heading is its name followed by
/// the parameters of the `def` its source shows; with no `def` to read, it lists none.
fn heading_text(block: Node<'_>) -> Option<String> {
    if block.first(".method-name").is_some() {
        return block.first(".method-heading").map(|heading| heading.text());
    }
    let name = id_name(block)?;
    let code = block
        .first(".method-source-code")
        .map(|code| code.raw_text_without(&[".ruby-comment"]))
        .unwrap_or_default();
    Some(format!("{name}{}", def_params(&code).unwrap_or_default()))
}

/// The parameters of the first `def` in the code, written as the heading lists them: `(a, b = 1)`
/// whether the `def` put them in parentheses or not. A `def` with none, or an endless one with no
/// list, gives an empty list.
fn def_params(code: &str) -> Option<String> {
    let rest = code.trim_start().strip_prefix("def")?;
    let rest = rest.strip_prefix(char::is_whitespace)?.trim_start();
    let after_name = rest.find(|c: char| c == '(' || c == ';' || c.is_whitespace())?;
    let rest = &rest[after_name..];
    if rest.starts_with('(') {
        return Some(rest.to_string());
    }
    let line = rest.split([';', '\n']).next().unwrap_or("").trim();
    Some(if line.is_empty() || line.starts_with('=') {
        String::new()
    } else {
        format!("({line})")
    })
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
/// superclass first. The included and extended modules are the sidebar's `Included Modules` and
/// `Extended With Modules` lists, whether a module is linked or only named.
const PAGE: PageSpec = PageSpec::new(
    Record::new(&[
        Field::within("version", ".footer-bottom", Read::With(version)),
        Field::within("heading", "h1.page-title", Read::With(heading)),
        Field::within(
            "superclass",
            "#parent-class-section > details > ul > li",
            Read::With(superclass),
        ),
        Field::within("includes", "#includes-section .include", Read::Text).many(),
        Field::within("extends", "#extends-section .extend", Read::Text).many(),
    ]),
    &[Section::new("main", "content", Record::new(&[])).nested(&[
        DESCRIPTION,
        CONSTANT,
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
