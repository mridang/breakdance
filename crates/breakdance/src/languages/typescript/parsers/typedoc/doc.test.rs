//! Unit tests for `doc`, kept beside the code they check.

use super::*;
use crate::base::html::spec::Value;
use scraper::Html;

fn block(html: &str) -> Vec<String> {
    let doc = Html::parse_fragment(html);
    Doc::parts(Node(doc.root_element()).first("div").unwrap())
}

fn values(fields: &[(&'static str, &[&str])]) -> Values {
    fields
        .iter()
        .map(|(name, items)| {
            let items = items.iter().map(|i| i.to_string()).collect();
            (*name, Value::List(items))
        })
        .collect()
}

#[test]
fn a_comment_block_gives_the_text_of_its_children_but_not_its_tags() {
    let parts = block(r#"<div><p>One  two.</p><p></p><div class="tsd-tag-x">no</div></div>"#);
    assert_eq!(parts, vec!["One two."]);
}

#[test]
fn a_deprecated_tag_gives_its_message_or_an_empty_one() {
    let doc = Html::parse_fragment(
        r#"<div><div class="tsd-tag-deprecated"><p>Old.</p></div><div
class="tsd-tag-deprecated"></div></div>"#,
    );
    let div = Node(doc.root_element()).first("div").unwrap();
    assert_eq!(Doc::deprecation(div).as_deref(), Some(""));
    let none = Html::parse_fragment("<div><p>x</p></div>");
    let div = Node(none.root_element()).first("div").unwrap();
    assert_eq!(Doc::deprecation(div), None);
}

#[test]
fn the_last_deprecation_wins_and_an_empty_message_is_none() {
    let read = values(&[("deprecated", &["Gone.", ""])]);
    let doc = Doc::new(&read, Labels(&[]));
    assert_eq!(doc.deprecated().unwrap().message, None);
}

#[test]
fn sources_give_the_first_location_and_the_last_note_of_each_relation() {
    let read = values(&[(
        "sources",
        &[
            "Inherited from A.x",
            "Defined in src\\a.ts:3",
            "Defined in b.ts:9",
            "Inherited from B.x.",
        ],
    )]);
    let doc = Doc::new(&read, Labels(&[]));
    let location = doc.location().unwrap();
    assert_eq!(
        (location.file.as_str(), location.line),
        ("src/a.ts", Some(3))
    );
    assert_eq!(doc.notes(), vec![("inherited_from", "B.x")]);
}

#[test]
fn labels_give_modifiers_in_order_and_annotations_once() {
    let printed = ["Beta", "Readonly", "Static", "Beta", "Internal"].map(String::from);
    let labels = Labels(&printed);
    assert_eq!(labels.modifiers(), vec!["static", "readonly"]);
    assert_eq!(labels.annotations(), vec!["@beta", "@internal"]);
    let read = values(&[]);
    assert!(Doc::new(&read, labels).internal());
}
