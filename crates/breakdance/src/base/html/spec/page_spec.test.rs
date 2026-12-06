//! Unit tests for `page_spec`, kept beside the code they check.

use super::*;
use crate::base::html::spec::{Field, Read};
use scraper::Html;

const FIELDS: &[Field] = &[Field::within("title", "h1", Read::Text)];
const METHOD: &[Field] = &[Field::within("name", "span.n", Read::Text)];
const LINKED: &[Field] = &[Field::within("title", "h1", Read::Linked)];
const FIRST_WINS: &[Field] = &[Field::within("title", "h1", Read::Text)];
/// Two sections that both select the `section.d` of the page's methods.
const FIRST_WINS_SECTIONS: &[Section] = &[
    Section::new("section.d", "first", Record::new(METHOD)),
    Section::new("section.fields section.d", "second", Record::new(METHOD)),
];

/// Names a link by its `data-name` attribute, and leaves links without one unnamed.
struct ByAttr;

impl Links for ByAttr {
    fn name(&self, link: Node<'_>) -> Option<String> {
        link.attr("data-name").map(String::from)
    }
}

static LINKS: ByAttr = ByAttr;

const PAGE: &str = "<html><body><h1>Box</h1>\
    <section class=\"methods\">\
    <section class=\"d\"><span class=\"n\">get</span></section>\
    </section>\
    <section class=\"fields\">\
    <section class=\"d\"><span class=\"n\">SIZE</span></section>\
    </section>\
    </body></html>";

/// A spec with a method section and a field section, both selecting `section.d`.
const SECTIONS: &[Section] = &[
    Section::new("section.methods section.d", "method", Record::new(METHOD)),
    Section::new("section.fields section.d", "field", Record::new(METHOD)),
];

#[test]
fn read_gives_the_own_values_and_members_in_document_order() {
    let doc = Html::parse_document(PAGE);
    let spec = PageSpec::new(Record::new(FIELDS), SECTIONS);
    let values = spec.read(Node(doc.root_element())).expect("a page");
    assert_eq!(values.own.text("title"), Some("Box"));
    let kinds: Vec<_> = values.members.iter().map(|m| m.kind).collect();
    assert_eq!(kinds, vec!["method", "field"]);
    assert_eq!(values.members[1].values.text("name"), Some("SIZE"));
}

#[test]
fn read_is_none_when_the_recognising_selector_is_absent() {
    let doc = Html::parse_document(PAGE);
    let spec = PageSpec::new(Record::new(FIELDS), SECTIONS).recognised_by("table");
    assert!(spec.read(Node(doc.root_element())).is_none());
}

#[test]
fn read_is_some_when_the_recognising_selector_matches() {
    let doc = Html::parse_document(PAGE);
    let spec = PageSpec::new(Record::new(FIELDS), SECTIONS).recognised_by("h1");
    assert!(spec.read(Node(doc.root_element())).is_some());
}

#[test]
fn read_is_none_when_a_required_field_has_no_value() {
    let doc = Html::parse_document(PAGE);
    let spec = PageSpec::new(Record::new(FIELDS), SECTIONS).requiring(&["subtitle"]);
    assert!(spec.read(Node(doc.root_element())).is_none());
}

#[test]
fn a_member_matched_by_an_earlier_section_is_not_read_again() {
    let doc = Html::parse_document(PAGE);
    let spec = PageSpec::new(Record::new(FIRST_WINS), FIRST_WINS_SECTIONS);
    let values = spec.read(Node(doc.root_element())).expect("a page");
    assert_eq!(values.members.len(), 2);
    assert!(values.members.iter().all(|m| m.kind == "first"));
}

#[test]
fn linking_names_the_links_of_the_page_text() {
    let doc = Html::parse_document("<html><body><h1><a data-name=\"X.Y\">y</a></h1></body></html>");
    let spec = PageSpec::new(Record::new(LINKED), &[]).linking(&LINKS);
    let values = spec.read(Node(doc.root_element())).expect("a page");
    assert_eq!(values.own.text("title"), Some("X.Y"));
}
