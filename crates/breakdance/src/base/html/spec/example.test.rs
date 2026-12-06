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

/// A method of a nested class: its name and return type.
const METHOD: Section = Section::new(
    "section.method",
    "method",
    Record::new(&[
        Field::within("name", "span.n", Read::Text),
        Field::within("type", "span.ret", Read::Text),
    ]),
);

/// A class of a nested module, holding its methods.
const NESTED_CLASS: Section = Section::new(
    "section.class",
    "class",
    Record::new(&[Field::within("name", "h3", Read::Text)]),
)
.nested(&[METHOD]);

/// The spec of a module page: the page's heading, and each module with its classes nested under it.
const MODULE: PageSpec = PageSpec::new(
    Record::new(&[Field::within("title", "h1", Read::Text)]),
    &[Section::new(
        "section.module",
        "module",
        Record::new(&[Field::within("name", "h2", Read::Text)]),
    )
    .nested(&[NESTED_CLASS])],
);

/// A nested page: a module, holding a class, holding two methods, plus a second class.
const NESTED_PAGE: &str = "<html><body><h1>Modules</h1>\
    <section class=\"module\"><h2>example.box</h2>\
    <section class=\"class\"><h3>Box</h3>\
    <section class=\"method\"><span class=\"n\">get</span> \
    <span class=\"ret\">String</span></section>\
    <section class=\"method\"><span class=\"n\">size</span> \
    <span class=\"ret\">int</span></section>\
    </section>\
    <section class=\"class\"><h3>Crate</h3></section>\
    </section>\
    </body></html>";

#[test]
fn a_nested_page_gives_each_module_its_classes_and_each_class_its_methods() {
    let doc = Html::parse_document(NESTED_PAGE);
    let values = MODULE
        .read(Node(doc.root_element()))
        .expect("a module page");
    assert_eq!(values.own.text("title"), Some("Modules"));
    assert_eq!(values.members.len(), 1);
    let module = &values.members[0];
    assert_eq!(module.values.text("name"), Some("example.box"));
    let classes = module.children_of("class");
    assert_eq!(classes.len(), 2);
    assert_eq!(classes[0].values.text("name"), Some("Box"));
    assert_eq!(classes[1].values.text("name"), Some("Crate"));
    let methods = classes[0].children_of("method");
    assert_eq!(methods.len(), 2);
    assert_eq!(methods[0].values.text("name"), Some("get"));
    assert_eq!(methods[1].values.text("type"), Some("int"));
}

#[test]
fn a_nested_member_is_not_also_listed_as_a_flat_member_of_the_page() {
    let doc = Html::parse_document(NESTED_PAGE);
    let values = MODULE
        .read(Node(doc.root_element()))
        .expect("a module page");
    assert!(values.of_kind("class").is_empty());
    assert!(values.of_kind("method").is_empty());
    assert!(values.members[0].children_of("method").is_empty());
}
