//! Unit tests for `section`, kept beside the code they check.

use super::*;
use crate::base::html::spec::{Field, Read};
use scraper::Html;

const FIELDS: &[Field] = &[
    Field::within("name", "span.n", Read::Text),
    Field::within("throws", "span.t", Read::Text),
];

#[test]
fn member_takes_the_section_kind_and_the_record_values() {
    let doc = Html::parse_fragment("<section class=\"d\"><span class=\"n\">get</span></section>");
    let el = Node(doc.root_element()).first("section").unwrap();
    let section = Section::new("section.d", "method", Record::new(FIELDS));
    let member = section.member(el, None).expect("a member");
    assert_eq!(member.kind, "method");
    assert_eq!(member.values.text("name"), Some("get"));
}

#[test]
fn requiring_keeps_a_member_that_has_the_field() {
    let doc = Html::parse_fragment("<section><span class=\"n\">get</span></section>");
    let el = Node(doc.root_element()).first("section").unwrap();
    let section = Section::new("section", "method", Record::new(FIELDS)).requiring("name");
    assert!(section.member(el, None).is_some());
}

#[test]
fn requiring_drops_a_member_that_lacks_the_field() {
    let doc = Html::parse_fragment("<section><span class=\"t\">IOException</span></section>");
    let el = Node(doc.root_element()).first("section").unwrap();
    let section = Section::new("section", "method", Record::new(FIELDS)).requiring("name");
    assert!(section.member(el, None).is_none());
}

#[test]
fn selector_matches_the_elements_it_names() {
    let doc = Html::parse_fragment("<section class=\"d\"></section><section></section>");
    let page = Node(doc.root_element());
    let section = Section::new("section.d", "method", Record::new(FIELDS));
    let matched: Vec<_> = page
        .all("section")
        .into_iter()
        .filter(|el| section.selector().matches(&el.0))
        .collect();
    assert_eq!(matched.len(), 1);
}
