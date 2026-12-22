//! Enum backing types: a changed or dropped backing type is breaking, a gained one is not.

use super::*;

const RULE: &str = "ENUM_BACKING_TYPE_CHANGED";

fn found(old: Option<&str>, new: Option<&str>) -> Vec<(String, String)> {
    messages(
        RULE,
        vec![enumeration("Level", old)],
        vec![enumeration("Level", new)],
    )
}

#[test]
fn a_backing_type_changing_from_string_to_int_is_reported() {
    assert_eq!(
        found(Some("string"), Some("int")),
        [(
            "Level".to_string(),
            "The type of the enum Level changed from string to int. Code that expects string fails."
                .to_string()
        )]
    );
}

#[test]
fn a_backing_type_changing_from_int_to_string_is_reported() {
    assert_eq!(found(Some("int"), Some("string")).len(), 1);
}

#[test]
fn a_backing_type_that_is_dropped_is_reported() {
    assert_eq!(found(Some("string"), None).len(), 1);
}

#[test]
fn an_unchanged_backing_type_is_not_reported() {
    assert!(found(Some("string"), Some("string")).is_empty());
    assert!(found(None, None).is_empty());
}

#[test]
fn an_enum_that_gains_a_backing_type_is_not_reported() {
    assert!(found(None, Some("string")).is_empty());
}

#[test]
fn a_class_with_a_backing_type_text_is_not_an_enum_change() {
    let mut old = class("A");
    old.ext
        .insert("backingType".into(), serde_json::json!("int"));
    assert!(messages(RULE, vec![old], vec![class("A")]).is_empty());
}
