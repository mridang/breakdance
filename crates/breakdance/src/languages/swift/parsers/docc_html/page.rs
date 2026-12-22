//! One rendered DocC page, read from its HTML. The page spec names every element the reader takes:
//! the eyebrow, title, canonical URL, breadcrumb, platforms, badges, source link and prose of the
//! whole page, the tokens of the declaration's code, and the relationship sections with their
//! entries. The values become a [`DocPage`], which gives them their Swift meaning.

use crate::base::html::spec::{Field, Member, PageSpec, PageValues, Read, Record, Section};
use crate::base::html::{Child, Node, Page};
use crate::languages::swift::model::{DocPage, Parts, Relation};
use crate::languages::swift::parser::Generator;

/// The page: the title block, the URL, breadcrumb, badges and prose, the declaration's code, and
/// the relationship sections with their entries. A page without an eyebrow, a title or a URL
/// documents nothing.
const PAGE: PageSpec = PageSpec::new(
    Record::new(&[
        Field::within("eyebrow", ".topictitle .eyebrow", Read::Text),
        Field::within("title", ".topictitle h1.title", Read::Text),
        Field::within("url", "meta[property='og:url']", Read::Attr("content")),
        Field::within("ancestors", ".hierarchy-item a.parent", Read::Text).many(),
        Field::within("platforms", ".availability .platform", Read::Text).many(),
        Field::within("deprecated", ".current ~ .badge-deprecated", Read::Exists),
        Field::within("requirement", ".requirement-metadata strong", Read::Text),
        Field::within("source", "a.declaration-source-link", Read::Attr("href")),
        Field::within("abstract", ".abstract", Read::Text),
        Field::within(
            "paragraphs",
            ".primary-content .content p",
            Read::With(paragraph),
        )
        .many(),
    ]),
    &[
        Section::new(
            "section.declaration pre.source code",
            "code",
            Record::new(&[
                Field::itself("kinds", Read::Each(kinds)).many(),
                Field::itself("spellings", Read::Each(spellings)).many(),
            ]),
        ),
        Section::new(
            ".contenttable-section",
            "relationships",
            Record::new(&[Field::within("title", "h3.contenttable-title", Read::Text)]),
        )
        .nested(&[Section::new(
            "li.relationships-item",
            "entry",
            Record::new(&[
                Field::within("href", "a", Read::Attr("href")),
                Field::itself("text", Read::Text),
            ]),
        )]),
    ],
)
.requiring(&["eyebrow", "title", "url"]);

/// Reads one rendered page into a [`DocPage`], or none for a page that documents no symbol and no
/// module (an API collection, an article).
pub(crate) fn read(text: &str) -> Option<DocPage> {
    let values = PAGE.read(Node(Page::parse(text).root()))?;
    let own = &values.own;
    let code = values.of_kind("code").into_iter().next();
    DocPage::new(Parts {
        generator: Generator::DoccHtml,
        heading: own.text("eyebrow")?.to_string(),
        url: own.text("url")?.to_string(),
        ancestors: own.list("ancestors").to_vec(),
        title: own.text("title")?.to_string(),
        tokens: tokens(code),
        platforms: own.list("platforms").to_vec(),
        constraints: None,
        deprecated: own.flag("deprecated"),
        synthesized: false,
        requirement: own.text("requirement").map(String::from),
        source: own.text("source").map(String::from),
        prose: own
            .text("abstract")
            .into_iter()
            .chain(own.list("paragraphs").iter().map(String::as_str))
            .map(String::from)
            .collect(),
        relations: relations(&values),
    })
}

/// The text of a body paragraph, or none for one inside a list or an aside.
fn paragraph(p: Node<'_>) -> Option<String> {
    let skipped = p
        .ancestors()
        .iter()
        .any(|a| matches!(a.tag(), "dl" | "aside"));
    (!skipped).then(|| p.text())
}

/// The declaration's tokens, each its class and its spelling, from the code's two lists.
fn tokens(code: Option<&Member>) -> Vec<(String, String)> {
    let list = |field| code.map_or(&[][..], |c| c.values.list(field));
    let pairs = list("kinds").iter().zip(list("spellings"));
    pairs.map(|(k, s)| (k.clone(), s.clone())).collect()
}

/// The `Conforms To` and `Inherits From` entries of the page, in page order, each linking to the
/// page its href names when the href points below `documentation/`.
fn relations(values: &PageValues) -> Vec<Relation> {
    let sections = values.of_kind("relationships").into_iter();
    sections
        .filter_map(|section| {
            let kind = match section.values.text("title")? {
                "Conforms To" => "conformsTo",
                "Inherits From" => "inheritsFrom",
                _ => return None,
            };
            let entries = section.children_of("entry").into_iter();
            Some(entries.map(move |entry| Relation {
                kind,
                link: entry.values.text("href").and_then(DocPage::url_key),
                text: entry.values.text("text").unwrap_or("").to_string(),
            }))
        })
        .flatten()
        .collect()
}

/// The token classes of the elements under a node, as kinds and spellings. Text outside any token
/// class is plain text, wrapping elements are walked through, and empty spellings are dropped.
fn walk(node: Node<'_>) -> Vec<(&'static str, String)> {
    node.nodes()
        .into_iter()
        .flat_map(|child| match child {
            Child::Element(el) => match class(el.attr("class").unwrap_or("")) {
                Some(kind) => vec![(kind, el.raw_text())],
                None => walk(el),
            },
            Child::Text(text) => vec![("text", text.to_string())],
        })
        .filter(|(_, spelling)| !spelling.is_empty())
        .collect()
}

/// The kinds of the tokens under an element.
fn kinds(node: Node<'_>) -> Vec<String> {
    walk(node).into_iter().map(|t| t.0.into()).collect()
}

/// The spellings of the tokens under an element.
fn spellings(node: Node<'_>) -> Vec<String> {
    walk(node).into_iter().map(|t| t.1).collect()
}

/// The token kind of a DocC class list, or none for an element that is not a token. A class
/// starting with `token-` that is not a known one is plain text.
fn class(class: &str) -> Option<&'static str> {
    class
        .split_whitespace()
        .find_map(|c| match c {
            "token-keyword" => Some("keyword"),
            "token-identifier" => Some("identifier"),
            "token-externalParam" => Some("externalParam"),
            "token-internalParam" => Some("internalParam"),
            "token-genericParameter" => Some("genericParameter"),
            "token-attribute" => Some("attribute"),
            "type-identifier-link" | "token-typeIdentifier" => Some("typeIdentifier"),
            _ => None,
        })
        .or_else(|| class.contains("token-").then_some("text"))
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "page.test.rs"]
mod tests;
