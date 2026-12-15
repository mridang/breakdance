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

fn source(html: &str) -> Option<String> {
    let doc = Html::parse_fragment(html);
    Doc::source(Node(doc.root_element()).first("li").unwrap())
}

#[test]
fn a_linked_definition_gives_the_path_and_line_of_the_link() {
    let read = source(
        r#"<ul><li>Defined in <a
href="https://github.com/o/r/blob/0a1b2c3d4e/src/index.ts#L320">index.ts:320</a></li></ul>"#,
    );
    assert_eq!(read.as_deref(), Some("Linked in src/index.ts:320"));
}

#[test]
fn a_definition_without_a_blob_link_to_a_line_keeps_its_text() {
    let hrefs = [
        "https://bitbucket.org/o/r/src/0a1b2c3d4e/src/index.ts#lines-320",
        "https://github.com/o/r/blob/0a1b2c3d4e/src/index.ts",
    ];
    for href in hrefs {
        let read = source(&format!(
            r#"<ul><li>Defined in <a href="{href}">index.ts:320</a></li></ul>"#
        ));
        assert_eq!(read.as_deref(), Some("Defined in index.ts:320"), "{href}");
    }
    let plain = source("<ul><li>Defined in index.ts:320</li></ul>");
    assert_eq!(plain.as_deref(), Some("Defined in index.ts:320"));
}

#[test]
fn a_relation_note_keeps_its_text() {
    let read = source(
        r#"<ul><li>Inherited from <a
href="https://github.com/o/r/blob/0a1b2c3d4e/src/a.ts#L1">A.x</a></li></ul>"#,
    );
    assert_eq!(read.as_deref(), Some("Inherited from A.x"));
}

#[test]
fn a_location_says_whether_a_link_gave_its_path() {
    let cases = [
        ("Linked in src/a.ts:3", true),
        ("Defined in src/a.ts:3", false),
    ];
    for (text, linked) in cases {
        let found = Doc::location_of(text).unwrap();
        assert_eq!(
            (found.file.as_str(), found.linked),
            ("src/a.ts", linked),
            "{text}"
        );
    }
}
