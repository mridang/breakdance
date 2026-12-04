//! Unit tests for `record`, kept beside the code they check.

use super::*;
use crate::base::html::spec::Read;
use scraper::Html;

const FIELDS: &[Field] = &[
    Field::within("name", "span.n", Read::Text),
    Field::within("missing", "span.none", Read::Text),
    Field::within("public", "span.p", Read::Exists),
];

#[test]
fn read_keeps_each_field_that_has_a_value() {
    let doc =
        Html::parse_fragment("<div><span class=\"n\">Box</span><span class=\"p\"></span></div>");
    let div = Node(doc.root_element()).first("div").unwrap();
    let values = Record::new(FIELDS).read(div, None);
    assert_eq!(values.text("name"), Some("Box"));
    assert!(values.flag("public"));
}

#[test]
fn read_leaves_out_a_field_with_no_value() {
    let doc = Html::parse_fragment("<div><span class=\"n\">Box</span></div>");
    let div = Node(doc.root_element()).first("div").unwrap();
    let values = Record::new(FIELDS).read(div, None);
    assert!(values.get("missing").is_none());
}

#[test]
fn read_of_an_empty_record_is_empty() {
    let doc = Html::parse_fragment("<div></div>");
    let div = Node(doc.root_element()).first("div").unwrap();
    let values = Record::new(&[]).read(div, None);
    assert_eq!(values, Values::default());
}
