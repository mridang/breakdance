//! Unit tests for `field`, kept beside the code they check.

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
fn within_reads_the_first_match_as_text() {
    let doc =
        Html::parse_fragment("<div><span class=\"n\">Box</span><span class=\"n\">Ax</span></div>");
    let div = Node(doc.root_element()).first("div").unwrap();
    let field = Field::within("name", "span.n", Read::Text);
    assert_eq!(field.value(div, None), Some(Value::Text("Box".to_string())));
}

#[test]
fn within_has_no_value_when_nothing_matches() {
    let doc = Html::parse_fragment("<div></div>");
    let div = Node(doc.root_element()).first("div").unwrap();
    let field = Field::within("name", "span.n", Read::Text);
    assert_eq!(field.value(div, None), None);
}

#[test]
fn itself_reads_the_scope_element() {
    let doc = Html::parse_fragment("<div id=\"x\"></div>");
    let div = Node(doc.root_element()).first("div").unwrap();
    let field = Field::itself("id", Read::Attr("id"));
    assert_eq!(field.value(div, None), Some(Value::Text("x".to_string())));
}

#[test]
fn many_reads_every_match_into_a_list_in_order() {
    let doc = Html::parse_fragment("<div><b>a</b><i>x</i><b>b</b></div>");
    let div = Node(doc.root_element()).first("div").unwrap();
    let field = Field::within("bold", "b", Read::Text).many();
    assert_eq!(
        field.value(div, None),
        Some(Value::List(vec!["a".to_string(), "b".to_string()]))
    );
}

#[test]
fn many_is_an_empty_list_when_nothing_matches() {
    let doc = Html::parse_fragment("<div></div>");
    let div = Node(doc.root_element()).first("div").unwrap();
    let field = Field::within("bold", "b", Read::Text).many();
    assert_eq!(field.value(div, None), Some(Value::List(vec![])));
}

#[test]
fn exists_is_true_when_the_selector_matches_and_false_otherwise() {
    let doc = Html::parse_fragment("<div><b>x</b></div>");
    let div = Node(doc.root_element()).first("div").unwrap();
    let present = Field::within("bold", "b", Read::Exists);
    let absent = Field::within("table", "table", Read::Exists);
    assert_eq!(present.value(div, None), Some(Value::Flag(true)));
    assert_eq!(absent.value(div, None), Some(Value::Flag(false)));
}

#[test]
fn skipping_drops_the_skipped_text_from_the_value() {
    let doc =
        Html::parse_fragment("<span class=\"sig\">Map<span class=\"tp\">&lt;K&gt;</span></span>");
    let sig = Node(doc.root_element()).first("span.sig").unwrap();
    let field = Field::itself("name", Read::Text).skipping(&["span.tp"]);
    assert_eq!(field.value(sig, None), Some(Value::Text("Map".to_string())));
}

#[test]
fn linked_names_the_links_the_page_gives() {
    let doc = Html::parse_fragment("<span><a data-name=\"X.Y\">y</a></span>");
    let span = Node(doc.root_element()).first("span").unwrap();
    let field = Field::itself("type", Read::Linked);
    assert_eq!(
        field.value(span, Some(&ByAttr)),
        Some(Value::Text("X.Y".to_string()))
    );
}

#[test]
fn an_attribute_that_is_absent_has_no_value() {
    let doc = Html::parse_fragment("<h1 class=\"t\"></h1>");
    let h1 = Node(doc.root_element()).first("h1").unwrap();
    let field = Field::itself("title", Read::Attr("title"));
    assert_eq!(field.value(h1, None), None);
}

#[test]
fn name_is_the_name_the_value_is_stored_under() {
    assert_eq!(Field::itself("title", Read::Text).name(), "title");
}
