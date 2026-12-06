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

#[test]
fn beside_reads_the_element_right_after_the_scope_element() {
    let doc = Html::parse_fragment("<dl><dt>name</dt><dd>Gets it.</dd></dl>");
    let dt = Node(doc.root_element()).first("dt").unwrap();
    let field = Field::beside("docs", "dd", Read::Text);
    assert_eq!(
        field.value(dt, None),
        Some(Value::Text("Gets it.".to_string()))
    );
}

#[test]
fn beside_has_no_value_when_the_next_element_does_not_match() {
    let doc = Html::parse_fragment("<dl><dt>name</dt><dt>other</dt></dl>");
    let dt = Node(doc.root_element()).first("dt").unwrap();
    let field = Field::beside("docs", "dd", Read::Text);
    assert_eq!(field.value(dt, None), None);
}

#[test]
fn split_turns_the_text_into_its_top_level_parts() {
    let doc = Html::parse_fragment("<div><span>i32, Map&lt;K, V&gt;, String</span></div>");
    let span = Node(doc.root_element()).first("div").unwrap();
    let field = Field::within("fields", "span", Read::Text).split();
    assert_eq!(
        field.value(span, None),
        Some(Value::List(vec![
            "i32".to_string(),
            "Map<K, V>".to_string(),
            "String".to_string(),
        ]))
    );
}

#[test]
fn split_is_off_by_default_so_the_text_is_kept_whole() {
    let doc = Html::parse_fragment("<div><span>i32, String</span></div>");
    let span = Node(doc.root_element()).first("div").unwrap();
    let field = Field::within("fields", "span", Read::Text);
    assert_eq!(
        field.value(span, None),
        Some(Value::Text("i32, String".to_string()))
    );
}

#[test]
fn split_with_many_splits_every_match_in_order() {
    let doc = Html::parse_fragment("<div><b>a, b</b><b>c</b></div>");
    let div = Node(doc.root_element()).first("div").unwrap();
    let field = Field::within("bold", "b", Read::Text).split().many();
    assert_eq!(
        field.value(div, None),
        Some(Value::List(vec![
            "a".to_string(),
            "b".to_string(),
            "c".to_string(),
        ]))
    );
}

#[test]
fn after_reads_the_following_elements_while_they_match() {
    let doc = Html::parse_fragment("<div><h3>t</h3><p>a</p><pre>b</pre><hr><p>c</p></div>");
    let h3 = Node(doc.root_element()).first("h3").unwrap();
    let field = Field::after("blocks", "p, pre", Read::Text).many();
    assert_eq!(
        field.value(h3, None),
        Some(Value::List(vec!["a".to_string(), "b".to_string()]))
    );
}

#[test]
fn after_read_once_takes_the_next_element_when_it_matches() {
    let doc = Html::parse_fragment("<div><h3>t</h3><p>a</p><p>b</p></div>");
    let h3 = Node(doc.root_element()).first("h3").unwrap();
    let field = Field::after("first", "p", Read::Text);
    assert_eq!(field.value(h3, None), Some(Value::Text("a".to_string())));
}

#[test]
fn after_has_no_value_when_the_next_element_does_not_match() {
    let doc = Html::parse_fragment("<div><h3>t</h3><hr><p>a</p></div>");
    let h3 = Node(doc.root_element()).first("h3").unwrap();
    assert_eq!(Field::after("first", "p", Read::Text).value(h3, None), None);
    assert_eq!(
        Field::after("all", "p", Read::Text).many().value(h3, None),
        Some(Value::List(vec![]))
    );
}

#[test]
fn many_takes_every_value_an_each_read_gives() {
    let words: fn(Node<'_>) -> Vec<String> =
        |node| node.text().split(' ').map(String::from).collect();
    let doc = Html::parse_fragment("<div><b>a b</b><b>c</b></div>");
    let div = Node(doc.root_element()).first("div").unwrap();
    let field = Field::within("words", "b", Read::Each(words)).many();
    assert_eq!(
        field.value(div, None),
        Some(Value::List(vec![
            "a".to_string(),
            "b".to_string(),
            "c".to_string()
        ]))
    );
}

#[test]
fn outside_skips_the_matches_inside_an_excluded_element() {
    let doc = Html::parse_fragment("<div><section><p>member</p></section><p>own</p></div>");
    let div = Node(doc.root_element()).first("div").unwrap();
    let field = Field::within("text", "p", Read::Text).outside("section");
    assert_eq!(field.value(div, None), Some(Value::Text("own".to_string())));
}

#[test]
fn outside_with_many_lists_only_the_matches_outside() {
    let doc = Html::parse_fragment("<div><section><p>in</p></section><p>a</p><p>b</p></div>");
    let div = Node(doc.root_element()).first("div").unwrap();
    let field = Field::within("text", "p", Read::Text)
        .many()
        .outside("section");
    assert_eq!(
        field.value(div, None),
        Some(Value::List(vec!["a".to_string(), "b".to_string()]))
    );
}

#[test]
fn outside_has_no_value_when_every_match_is_inside() {
    let doc = Html::parse_fragment("<div><section><p>member</p></section></div>");
    let div = Node(doc.root_element()).first("div").unwrap();
    let field = Field::within("text", "p", Read::Text).outside("section");
    assert_eq!(field.value(div, None), None);
}
