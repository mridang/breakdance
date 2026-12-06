//! Unit tests for `read`, kept beside the code they check.

use super::*;
use scraper::Html;

/// Names a link by its `data-name` attribute, and leaves links without one unnamed.
struct ByAttr;

impl Links for ByAttr {
    fn name(&self, link: Node<'_>) -> Option<String> {
        link.attr("data-name").map(String::from)
    }
}

/// Docstring rules that make each `p` a paragraph.
static PARAGRAPHS: Docs = Docs {
    skip: &[],
    raw: &[],
    blocks: &["p"],
};

#[test]
fn text_collapses_whitespace_and_keeps_links_as_written() {
    let doc = Html::parse_fragment("<p>  A <a data-name=\"X.Y\">y</a>\n  b </p>");
    let p = Node(doc.root_element()).first("p").unwrap();
    assert_eq!(
        Read::Text.of(p, &[], Some(&ByAttr)),
        Some("A y b".to_string())
    );
}

#[test]
fn linked_names_a_link_and_shows_the_rest_as_written() {
    let doc = Html::parse_fragment("<p>See <a data-name=\"X.Y\">y</a> and <a>z</a></p>");
    let p = Node(doc.root_element()).first("p").unwrap();
    assert_eq!(
        Read::Linked.of(p, &[], Some(&ByAttr)),
        Some("See X.Y and z".to_string())
    );
}

#[test]
fn raw_keeps_the_whitespace_the_markup_holds() {
    let doc = Html::parse_fragment("<p> a  <b>b</b> </p>");
    let p = Node(doc.root_element()).first("p").unwrap();
    assert_eq!(Read::Raw.of(p, &[], None), Some(" a  b ".to_string()));
}

#[test]
fn own_leaves_out_the_text_of_child_elements() {
    let doc = Html::parse_fragment("<p>a <b>b</b> c</p>");
    let p = Node(doc.root_element()).first("p").unwrap();
    assert_eq!(Read::Own.of(p, &[], None), Some("a c".to_string()));
}

#[test]
fn attr_reads_a_present_attribute_and_has_no_value_when_absent() {
    let doc = Html::parse_fragment("<a href=\"x.html\">t</a>");
    let a = Node(doc.root_element()).first("a").unwrap();
    assert_eq!(
        Read::Attr("href").of(a, &[], None),
        Some("x.html".to_string())
    );
    assert_eq!(Read::Attr("title").of(a, &[], None), None);
}

#[test]
fn docs_reads_the_paragraphs_under_the_node() {
    let doc = Html::parse_fragment("<div><p>One</p><p>Two</p></div>");
    let div = Node(doc.root_element()).first("div").unwrap();
    assert_eq!(
        Read::Docs(&PARAGRAPHS).of(div, &[], None),
        Some("One\n\nTwo".to_string())
    );
}

#[test]
fn exists_has_no_text_because_the_field_answers_it() {
    let doc = Html::parse_fragment("<p>x</p>");
    let p = Node(doc.root_element()).first("p").unwrap();
    assert_eq!(Read::Exists.of(p, &[], None), None);
}

#[test]
fn lines_starts_a_line_at_each_named_element_and_drops_empty_lines() {
    let doc = Html::parse_fragment("<div> a <b>b</b> <p>c  d</p> <p> </p><p>e</p></div>");
    let div = Node(doc.root_element()).first("div").unwrap();
    assert_eq!(
        Read::Lines(&["p"]).of(div, &[], None),
        Some("a b\nc d\ne".to_string())
    );
}

#[test]
fn with_reads_the_element_by_the_given_function() {
    let tag: fn(Node<'_>) -> Option<String> = |node| Some(node.tag().to_uppercase());
    let doc = Html::parse_fragment("<p>x</p>");
    let p = Node(doc.root_element()).first("p").unwrap();
    assert_eq!(Read::With(tag).of(p, &[], None), Some("P".to_string()));
}

#[test]
fn each_read_once_gives_its_first_value_and_all_gives_every_value() {
    let words: fn(Node<'_>) -> Vec<String> =
        |node| node.text().split(' ').map(String::from).collect();
    let doc = Html::parse_fragment("<p>x y</p>");
    let p = Node(doc.root_element()).first("p").unwrap();
    assert_eq!(Read::Each(words).of(p, &[], None), Some("x".to_string()));
    assert_eq!(
        Read::Each(words).all(p, &[], None),
        vec!["x".to_string(), "y".to_string()]
    );
}

#[test]
fn all_gives_the_one_value_of_any_other_read() {
    let doc = Html::parse_fragment("<a href=\"x\">t</a>");
    let a = Node(doc.root_element()).first("a").unwrap();
    assert_eq!(Read::Text.all(a, &[], None), vec!["t".to_string()]);
    assert!(Read::Attr("title").all(a, &[], None).is_empty());
}
