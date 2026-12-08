//! One YARD class or module page. The page spec names every element the reader takes: the title,
//! the heading and the superclass from the whole page, and under `#content` the overview
//! docstring and tags, the summary entries, the constants, the definition terms and the member
//! blocks, each block with its own docstring and tags. The values are read into the shared model
//! (`Namespace`, `Constant` and `Block`), and the readers here give them their YARD meaning.

use crate::base::html::spec::{Field, PageSpec, Read, Record, Section};
use crate::base::html::{Node, Page};
use crate::languages::ruby::doc::Docstring;
use crate::languages::ruby::model::{Constant, Namespace};

/// A docstring: its text, with the notes it carries nested as tags.
const DOCSTRING: Section = Section::new(
    ".docstring",
    "docstring",
    Record::new(&[Field::itself("text", Read::With(Docstring::text))]),
)
.nested(&[
    Section::new(".note.deprecated", "deprecated", NOTE),
    Section::new(".note.private", "api", NOTE),
    Section::new(".note.notetag", "note", NOTE),
]);

/// A note of a docstring: the inline text it carries.
const NOTE: Record = Record::new(&[Field::within("text", ".inline", Read::Text)]);

/// A tag section list, with one nested tag per list item or example.
const TAGS: Section = Section::new(".tags", "tags", Record::new(&[])).nested(&[
    Section::new(".tags > ul.param > li", "param", ITEM),
    Section::new(".tags > ul.return > li", "return", ITEM),
    Section::new(".tags > ul.raise > li", "raise", ITEM),
    Section::new(".tags > ul.see > li", "see", SEE),
    Section::new(
        ".tags > .examples pre",
        "example",
        Record::new(&[Field::itself("text", Read::Raw)]),
    ),
]);

/// The name a tag item gives.
const NAME: Field = Field::within("name", ".name", Read::Text);

/// The types a tag item lists.
const TYPES: Field = Field::within("types", ".type tt", Read::Text).many();

/// A tag item: its name, its types and its inline description.
const ITEM: Record = Record::new(&[NAME, TYPES, Field::within("text", ".inline", Read::Text)]);

/// A see-also item: its name, its types and its whole text.
const SEE: Record = Record::new(&[NAME, TYPES, Field::itself("text", Read::Text)]);

/// The scope a YARD heading's anchor names: `-class_method` anchors a class member.
fn yard_scope(signature: Node<'_>) -> Option<String> {
    let class = signature.attr("id")?.ends_with("-class_method");
    Some(if class { "class" } else { "instance" }.into())
}

/// A method or attribute block: its heading's anchor, scope, name, text, extras and aliases, and
/// the source line that names its file.
const BLOCK: Record = Record::new(&[
    Field::within("anchor", ".signature", Read::Attr("id")),
    Field::within("scope", ".signature", Read::With(yard_scope)),
    Field::within("name", ".signature strong", Read::Text),
    Field::within("heading", ".signature", Read::Text).skipping(&[
        ".aliases",
        ".extras",
        ".note",
        ".deprecated",
    ]),
    Field::within("extras", ".signature span.extras", Read::Text),
    Field::within("aliases", ".signature .aliases span[id]", Read::Text).many(),
    Field::within("source", ".source_code .info.file", Read::Raw),
]);

/// The page: its title, heading and superclass, and the content with everything nested in it.
const PAGE: PageSpec = PageSpec::new(
    Record::new(&[
        Field::within("version", "title", Read::Text),
        Field::within("heading", "#content h1", Read::Text).skipping(&[".note"]),
        Field::within("superclass", "#content .inheritName", Read::Text),
    ]),
    &[
        Section::new("#content", "content", Record::new(&[])).nested(&[
            DOCSTRING,
            TAGS,
            Section::new(
                "ul.summary > li",
                "summary",
                Record::new(&[
                    Field::within("href", "a", Read::Attr("href")),
                    Field::itself("classes", Read::Attr("class")),
                ]),
            )
            .requiring("href"),
            Section::new(
                "dl.constants > dt",
                "constant",
                Record::new(&[
                    Field::itself("id", Read::Attr("id")),
                    Field::within("docs", ".docstring", Read::With(Docstring::text)),
                    Field::beside("dd", "dd", Read::Exists),
                    Field::beside("value", "dd", Read::With(Constant::value)),
                ]),
            ),
            Section::new(
                "dt",
                "definition",
                Record::new(&[
                    Field::itself("term", Read::Text),
                    Field::beside("names", "dd", Read::With(Namespace::names)),
                    Field::beside("line", "dd", Read::With(Namespace::first_line)),
                ]),
            ),
            Section::new("[id$=attr_details] > .method_details", "attribute", BLOCK)
                .requiring("name")
                .nested(&[DOCSTRING, TAGS]),
            Section::new(".method_details", "method", BLOCK)
                .requiring("name")
                .nested(&[DOCSTRING, TAGS]),
        ]),
    ],
);

/// One YARD page as read: the YARD version its title names, and the class or module it
/// documents, if it documents one.
pub(crate) struct YardPage {
    /// The YARD version, the word after `YARD ` in the title.
    pub(crate) version: Option<String>,
    /// The class or module the page documents.
    pub(crate) namespace: Option<Namespace>,
}

impl YardPage {
    /// Reads one page of `yard doc` output.
    pub(crate) fn read(text: &str) -> Self {
        let html = Page::parse(text);
        let values = PAGE.read(Node(html.root()));
        let version = values
            .as_ref()
            .and_then(|page| page.own.text("version"))
            .and_then(|title| title.split("YARD ").nth(1))
            .and_then(|rest| rest.split_whitespace().next())
            .map(String::from);
        Self {
            version,
            namespace: values.and_then(Namespace::of),
        }
    }
}

impl Namespace {
    /// The names a definition value lists, joined by commas: its object links, else its text.
    fn names(dd: Node<'_>) -> Option<String> {
        let links: Vec<String> = dd.all(".object_link").iter().map(|a| a.text()).collect();
        Some(if links.is_empty() {
            dd.text()
        } else {
            links.join(",")
        })
    }

    /// The first non-empty line of a definition value, each run of text split on its own.
    fn first_line(dd: Node<'_>) -> Option<String> {
        dd.0.text()
            .flat_map(str::lines)
            .map(str::trim)
            .find(|line| !line.is_empty())
            .map(String::from)
    }
}

impl Constant<'_> {
    /// The value a constant's `dd` shows in its code block.
    fn value(dd: Node<'_>) -> Option<String> {
        dd.first("pre").map(|pre| pre.text())
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "page.test.rs"]
mod tests;
