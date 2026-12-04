//! Unit tests for `value`, kept beside the code they check.

use super::*;

#[test]
fn values_of_the_same_kind_and_content_are_equal() {
    assert_eq!(Value::Text("a".into()), Value::Text("a".into()));
    assert_eq!(Value::List(vec!["a".into()]), Value::List(vec!["a".into()]));
    assert_eq!(Value::Flag(true), Value::Flag(true));
}

#[test]
fn values_of_different_kinds_or_content_are_not_equal() {
    assert_ne!(Value::Text("a".into()), Value::Text("b".into()));
    assert_ne!(Value::Text("a".into()), Value::List(vec!["a".into()]));
    assert_ne!(Value::Flag(true), Value::Flag(false));
}
