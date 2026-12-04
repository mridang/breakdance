//! Unit tests for `node`, kept beside the code they check.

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
fn first_and_all_select_descendants_in_order() {
    let doc = Html::parse_fragment("<ul><li class=\"a\">1</li><li>2</li></ul>");
    let root = Node(doc.root_element());
    assert_eq!(root.first("li").map(|n| n.text()), Some("1".to_string()));
    assert_eq!(root.all("li").len(), 2);
}

#[test]
fn first_and_all_find_nothing_for_a_missing_element() {
    let doc = Html::parse_fragment("<p>x</p>");
    let root = Node(doc.root_element());
    assert!(root.first("table").is_none());
    assert!(root.all("table").is_empty());
}

#[test]
fn has_reports_whether_any_descendant_matches() {
    let doc = Html::parse_fragment("<p><code>x</code></p>");
    let root = Node(doc.root_element());
    assert!(root.has("code"));
    assert!(!root.has("table"));
}

#[test]
fn children_are_the_direct_elements_only() {
    let doc = Html::parse_fragment("<div><p>a</p>text<span><i>b</i></span></div>");
    let div = Node(doc.root_element()).first("div").unwrap();
    let tags: Vec<&str> = div.children().into_iter().map(|n| n.tag()).collect();
    assert_eq!(tags, vec!["p", "span"]);
}

#[test]
fn parent_is_the_enclosing_element() {
    let doc = Html::parse_fragment("<div><p>a</p></div>");
    let p = Node(doc.root_element()).first("p").unwrap();
    assert_eq!(p.parent().map(|n| n.tag()), Some("div"));
}

#[test]
fn ancestors_run_nearest_first_without_the_element_itself() {
    let doc = Html::parse_fragment("<div><p>a</p></div>");
    let p = Node(doc.root_element()).first("p").unwrap();
    let tags: Vec<&str> = p.ancestors().into_iter().map(|n| n.tag()).collect();
    assert_eq!(tags, vec!["div", "html"]);
}

#[test]
fn next_siblings_are_the_following_elements() {
    let doc = Html::parse_fragment("<div><p>a</p>text<span>b</span><i>c</i></div>");
    let p = Node(doc.root_element()).first("p").unwrap();
    let tags: Vec<&str> = p.next_siblings().into_iter().map(|n| n.tag()).collect();
    assert_eq!(tags, vec!["span", "i"]);
}

#[test]
fn attr_reads_a_present_attribute_and_misses_an_absent_one() {
    let doc = Html::parse_fragment("<a href=\"x\">l</a>");
    let a = Node(doc.root_element()).first("a").unwrap();
    assert_eq!(a.attr("href"), Some("x"));
    assert_eq!(a.attr("title"), None);
}

#[test]
fn has_class_matches_whole_class_names() {
    let doc = Html::parse_fragment("<p class=\"one two\">x</p>");
    let p = Node(doc.root_element()).first("p").unwrap();
    assert!(p.has_class("two"));
    assert!(!p.has_class("tw"));
}

#[test]
fn text_collapses_whitespace_across_children() {
    let doc = Html::parse_fragment("<p> a \n  b <i>c</i> </p>");
    let p = Node(doc.root_element()).first("p").unwrap();
    assert_eq!(p.text(), "a b c");
}

#[test]
fn text_of_nothing_is_empty() {
    let doc = Html::parse_fragment("");
    assert_eq!(Node(doc.root_element()).text(), "");
}

#[test]
fn own_text_leaves_out_child_elements() {
    let doc = Html::parse_fragment("<p>a <i>skip</i>  b</p>");
    let p = Node(doc.root_element()).first("p").unwrap();
    assert_eq!(p.own_text(), "a b");
}

#[test]
fn linked_text_replaces_named_links_and_keeps_other_whitespace() {
    let doc = Html::parse_fragment("<p>see  <a data-name=\"x.Y\"><code>Y</code></a>,  done</p>");
    let p = Node(doc.root_element()).first("p").unwrap();
    assert_eq!(p.linked_text(&ByAttr), "see  x.Y,  done");
}

#[test]
fn linked_text_shows_the_text_of_an_unnamed_link() {
    let doc = Html::parse_fragment("<p><a>plain</a> and <a data-name=\"q\">named</a></p>");
    let p = Node(doc.root_element()).first("p").unwrap();
    assert_eq!(p.linked_text(&ByAttr), "plain and q");
}
