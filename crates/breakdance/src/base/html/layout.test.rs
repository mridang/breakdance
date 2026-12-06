//! Unit tests for `layout`, kept beside the private code they check.

use super::*;
use crate::base::html::Page;

const LAYOUT: Layout = Layout {
    object: "div.doc-object",
    kinds: &[("doc-class", "class"), ("doc-function", "function")],
    anchors: &[],
    heading: "h2",
    signature: "code",
    labels: "small",
    contents: "doc-contents",
    docs_skip: "table",
    bases: "code",
    nests_in: &["class"],
};

fn kind_for(html: &str) -> Option<&'static str> {
    let page = Page::parse(html);
    let el = page.select("div").unwrap()[0];
    LAYOUT.kind_of(&el)
}

#[test]
fn kind_comes_from_the_matching_class() {
    assert_eq!(
        kind_for(r#"<div class="doc-function"></div>"#),
        Some("function")
    );
}

#[test]
fn the_earlier_kind_wins_when_an_element_carries_two_classes() {
    assert_eq!(
        kind_for(r#"<div class="doc-function doc-class"></div>"#),
        Some("class")
    );
}

#[test]
fn an_element_without_an_object_class_has_no_kind() {
    assert_eq!(kind_for(r#"<div class="other"></div>"#), None);
}
