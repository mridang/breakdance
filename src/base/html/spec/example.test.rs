//! A complete small spec for a javadoc-like class page, read end to end. A language writes its spec
//! the same way: const fields and sections, then one `read` call.

use super::*;
use crate::base::html::{Links, Node};
use scraper::Html;

/// Names a link by its `data-name` attribute, which the page carries with the qualified name.
struct JavadocLinks;

impl Links for JavadocLinks {
    fn name(&self, link: Node<'_>) -> Option<String> {
        link.attr("data-name").map(String::from)
    }
}

/// The docstring of a class or member: its paragraphs, one per `p`.
const DOCS: crate::base::html::Docs = crate::base::html::Docs {
    skip: &[],
    raw: &[],
    blocks: &["p"],
};

/// The fields of a method or field detail section.
const MEMBER: Record = Record::new(&[
    Field::within("name", "span.element-name", Read::Text),
    Field::within("modifiers", "span.modifiers", Read::Text),
    Field::within("type", "span.return-type", Read::Linked),
    Field::within("docs", "div.block", Read::Docs(&DOCS)),
]);

/// The spec of a class page: its own fields, and its methods and fields as sections.
const CLASS: PageSpec = PageSpec::new(
    Record::new(&[
        Field::within("title", "div.header h1", Read::Attr("title")),
        Field::within("name", "div.type-signature span.element-name", Read::Text),
        Field::within(
            "extends",
            "div.type-signature span.extends-implements",
            Read::Linked,
        ),
        Field::within(
            "docs",
            "section.class-description div.block",
            Read::Docs(&DOCS),
        ),
    ]),
    &[
        Section::new("section.method-details section.detail", "method", MEMBER),
        Section::new("section.field-details section.detail", "field", MEMBER),
    ],
)
.recognised_by("div.type-signature")
.requiring(&["name"])
.linking(&JavadocLinks);

/// A javadoc class page with one method and one field.
const PAGE: &str = "<html><head><meta name=\"description\" content=\"class: Box\"></head><body>\
    <div class=\"header\"><h1 title=\"Class Box\">Box</h1></div>\
    <div class=\"type-signature\"><span class=\"modifiers\">public class</span> \
    <span class=\"element-name\">Box</span> \
    <span class=\"extends-implements\">extends <a data-name=\"com.example.Base\">Base</a></span>\
    </div>\
    <section class=\"class-description\"><div class=\"block\"><p>A box.</p></div></section>\
    <section class=\"method-details\"><section class=\"detail\">\
    <div class=\"member-signature\"><span class=\"modifiers\">public</span> \
    <span class=\"return-type\"><a data-name=\"java.lang.String\">String</a></span> \
    <span class=\"element-name\">get</span></div>\
    <div class=\"block\"><p>Gets it.</p></div></section></section>\
    <section class=\"field-details\"><section class=\"detail\">\
    <div class=\"member-signature\"><span class=\"modifiers\">public static</span> \
    <span class=\"return-type\">int</span> <span class=\"element-name\">SIZE</span></div>\
    </section></section>\
    </body></html>";

#[test]
fn a_class_page_gives_its_own_values() {
    let doc = Html::parse_document(PAGE);
    let values = CLASS.read(Node(doc.root_element())).expect("a class page");
    assert_eq!(values.own.text("title"), Some("Class Box"));
    assert_eq!(values.own.text("name"), Some("Box"));
    assert_eq!(values.own.text("extends"), Some("extends com.example.Base"));
    assert_eq!(values.own.text("docs"), Some("A box."));
}

#[test]
fn a_class_page_gives_its_members_in_document_order_with_their_kinds() {
    let doc = Html::parse_document(PAGE);
    let values = CLASS.read(Node(doc.root_element())).expect("a class page");
    let kinds: Vec<_> = values.members.iter().map(|m| m.kind).collect();
    assert_eq!(kinds, vec!["method", "field"]);
    let method = &values.members[0].values;
    assert_eq!(method.text("name"), Some("get"));
    assert_eq!(method.text("type"), Some("java.lang.String"));
    assert_eq!(method.text("docs"), Some("Gets it."));
    assert_eq!(values.members[1].values.text("name"), Some("SIZE"));
}

#[test]
fn a_page_without_a_type_signature_is_not_a_class_page() {
    let doc = Html::parse_document("<html><body><h1 title=\"Index\">Index</h1></body></html>");
    assert!(CLASS.read(Node(doc.root_element())).is_none());
}
