//! Unit tests for `values`, kept beside the code they check.

use super::*;

/// Values for the tests: a text, a list and a flag set to true, and a flag set to false.
fn sample() -> Values {
    vec![
        ("name", Value::Text("Box".to_string())),
        (
            "params",
            Value::List(vec!["a".to_string(), "b".to_string()]),
        ),
        ("public", Value::Flag(true)),
        ("static", Value::Flag(false)),
    ]
    .into_iter()
    .collect()
}

#[test]
fn text_reads_a_text_field() {
    assert_eq!(sample().text("name"), Some("Box"));
}

#[test]
fn text_is_none_for_a_list_or_an_absent_field() {
    assert_eq!(sample().text("params"), None);
    assert_eq!(sample().text("missing"), None);
}

#[test]
fn list_reads_a_list_field_in_order() {
    assert_eq!(sample().list("params"), ["a".to_string(), "b".to_string()]);
}

#[test]
fn list_is_empty_for_an_absent_field() {
    assert!(sample().list("missing").is_empty());
}

#[test]
fn flag_is_true_only_when_the_flag_is_set() {
    assert!(sample().flag("public"));
    assert!(!sample().flag("static"));
    assert!(!sample().flag("missing"));
}

#[test]
fn get_returns_the_stored_value() {
    assert_eq!(sample().get("name"), Some(&Value::Text("Box".to_string())));
    assert_eq!(sample().get("missing"), None);
}

#[test]
fn a_later_value_for_a_name_replaces_an_earlier_one() {
    let values: Values = vec![
        ("name", Value::Text("first".to_string())),
        ("name", Value::Text("second".to_string())),
    ]
    .into_iter()
    .collect();
    assert_eq!(values.text("name"), Some("second"));
}
