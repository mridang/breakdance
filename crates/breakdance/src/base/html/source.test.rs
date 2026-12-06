//! Unit tests for `source`, kept beside the code they check.

use super::*;
use scraper::{Html, Selector};

/// The first element of the markup that matches the selector.
fn first<'a>(doc: &'a Html, css: &str) -> ElementRef<'a> {
    doc.root_element()
        .select(&Selector::parse(css).unwrap())
        .next()
        .unwrap()
}

#[test]
fn attr_reads_the_attribute_value() {
    let doc = Html::parse_fragment("<h3 id=\"A\">x</h3>");
    assert_eq!(Source::Attr("id").read(first(&doc, "h3")), "A");
}

#[test]
fn a_missing_attribute_reads_as_empty() {
    let doc = Html::parse_fragment("<p>x</p>");
    assert_eq!(Source::Attr("href").read(first(&doc, "p")), "");
}

#[test]
fn text_reads_the_collapsed_text() {
    let doc = Html::parse_fragment("<p> a \n  b <i>c</i> </p>");
    assert_eq!(Source::Text.read(first(&doc, "p")), "a b c");
}
