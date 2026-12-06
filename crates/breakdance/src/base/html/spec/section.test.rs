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

/// A child section of `section.c` elements, each read with the `span.n` name.
const CHILD: Section = Section::new("section.c", "child", Record::new(FIELDS));

/// A parent section of `section.m` elements, with `CHILD` nested under each by containment.
const PARENT: Section = Section::new("section.m", "parent", Record::new(FIELDS)).nested(&[CHILD]);

#[test]
fn nested_members_are_the_matching_elements_inside_the_member() {
    let doc = Html::parse_fragment(
        "<section class=\"m\"><section class=\"c\"><span class=\"n\">A</span></section>\
         <section class=\"c\"><span class=\"n\">B</span></section></section>\
         <section class=\"c\"><span class=\"n\">Outside</span></section>",
    );
    let el = Node(doc.root_element()).first("section.m").unwrap();
    let member = PARENT.member(el, None).expect("a member");
    let names: Vec<_> = member
        .children
        .iter()
        .map(|c| c.values.text("name"))
        .collect();
    assert_eq!(names, vec![Some("A"), Some("B")]);
    assert_eq!(member.children[0].kind, "child");
}

#[test]
fn a_child_inside_a_child_is_left_to_its_outer_child() {
    let doc = Html::parse_fragment(
        "<section class=\"m\"><section class=\"c\"><span class=\"n\">Outer</span>\
         <section class=\"c\"><span class=\"n\">Inner</span></section></section></section>",
    );
    let el = Node(doc.root_element()).first("section.m").unwrap();
    let member = PARENT.member(el, None).expect("a member");
    let names: Vec<_> = member
        .children
        .iter()
        .map(|c| c.values.text("name"))
        .collect();
    assert_eq!(names, vec![Some("Outer")]);
}

#[test]
fn a_section_without_nesting_gives_its_members_no_children() {
    let doc = Html::parse_fragment(
        "<section class=\"m\"><section class=\"c\"><span class=\"n\">A</span></section></section>",
    );
    let el = Node(doc.root_element()).first("section.m").unwrap();
    let flat = Section::new("section.m", "parent", Record::new(FIELDS));
    assert!(flat.member(el, None).expect("a member").children.is_empty());
}

/// A child section of `h3` headings, each read as its own text.
const HEADING_CHILD: Section = Section::new("h3", "child", Record::new(TITLE));

/// A parent section of `h2` headings, with `HEADING_CHILD` nested under each by heading level.
const HEADED: Section =
    Section::new("h2", "module", Record::new(TITLE)).nested_by_heading(&[HEADING_CHILD]);

/// The text of a heading, read as the whole element.
const TITLE: &[Field] = &[Field::itself("name", Read::Text)];

#[test]
fn heading_children_are_the_deeper_headings_before_the_next_heading_of_the_same_level() {
    let doc =
        Html::parse_fragment("<h2>Mod</h2><h3>A</h3><p>text</p><h3>B</h3><h2>Next</h2><h3>C</h3>");
    let el = Node(doc.root_element()).first("h2").unwrap();
    let member = HEADED.member(el, None).expect("a member");
    let names: Vec<_> = member
        .children
        .iter()
        .map(|c| c.values.text("name"))
        .collect();
    assert_eq!(names, vec![Some("A"), Some("B")]);
}

#[test]
fn a_member_that_is_not_a_heading_has_no_heading_children() {
    let doc = Html::parse_fragment("<div><h3>A</h3></div>");
    let el = Node(doc.root_element()).first("div").unwrap();
    let div = Section::new("div", "block", Record::new(TITLE)).nested_by_heading(&[HEADING_CHILD]);
    assert!(div.member(el, None).expect("a member").children.is_empty());
}

/// A section of `h3` headings, each with the `CHILD` sections of its enclosing `details` nested.
const ENCLOSED: Section =
    Section::new("h3", "impl", Record::new(TITLE)).nested_in("details", &[CHILD]);

#[test]
fn enclosed_children_are_the_matching_elements_inside_the_nearest_enclosing_ancestor() {
    let doc = Html::parse_fragment(
        "<details><summary><h3>Impl</h3></summary><div><section class=\"c\"><span \
         class=\"n\">A</span></section></div></details><section class=\"c\"><span \
         class=\"n\">Outside</span></section>",
    );
    let el = Node(doc.root_element()).first("h3").unwrap();
    let member = ENCLOSED.member(el, None).expect("a member");
    let names: Vec<_> = member
        .children
        .iter()
        .map(|c| c.values.text("name"))
        .collect();
    assert_eq!(names, vec![Some("A")]);
}

#[test]
fn a_member_with_no_enclosing_ancestor_has_no_enclosed_children() {
    let doc = Html::parse_fragment(
        "<div><h3>Impl</h3><section class=\"c\"><span class=\"n\">A</span></section></div>",
    );
    let el = Node(doc.root_element()).first("h3").unwrap();
    assert!(
        ENCLOSED
            .member(el, None)
            .expect("a member")
            .children
            .is_empty()
    );
}
