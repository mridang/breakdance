//! Unit tests for `walk`, kept beside the code they check.

use super::*;
use scraper::Html;

/// Names a link by its `data-name` attribute, and leaves links without one unnamed.
struct ByAttr;

impl Links for ByAttr {
    fn name(&self, link: Node<'_>) -> Option<String> {
        link.attr("data-name").map(String::from)
    }
}

#[test]
fn text_drops_a_skipped_element_with_its_text() {
    let doc = Html::parse_fragment("<p>a<span class=\"x\">b</span>c</p>");
    let p = Node(doc.root_element()).first("p").unwrap().0;
    assert_eq!(Walk::new(&["span.x"], None).text(p), "ac");
}

#[test]
fn text_drops_a_skipped_element_nested_deeper() {
    let doc = Html::parse_fragment("<p>a<i><span class=\"x\">b</span></i>c</p>");
    let p = Node(doc.root_element()).first("p").unwrap().0;
    assert_eq!(Walk::new(&["span.x"], None).text(p), "ac");
}

#[test]
fn text_names_each_link_when_links_are_given() {
    let doc = Html::parse_fragment("<p><a data-name=\"N\">t</a></p>");
    let p = Node(doc.root_element()).first("p").unwrap().0;
    assert_eq!(Walk::new(&[], Some(&ByAttr)).text(p), "N");
}

#[test]
fn text_shows_a_link_as_written_when_it_has_no_name() {
    let doc = Html::parse_fragment("<p><a>t</a></p>");
    let p = Node(doc.root_element()).first("p").unwrap().0;
    assert_eq!(Walk::new(&[], Some(&ByAttr)).text(p), "t");
}

#[test]
fn text_shows_links_as_written_without_links() {
    let doc = Html::parse_fragment("<p><a data-name=\"N\">t</a></p>");
    let p = Node(doc.root_element()).first("p").unwrap().0;
    assert_eq!(Walk::new(&[], None).text(p), "t");
}
