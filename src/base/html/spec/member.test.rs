//! Unit tests for `member`, kept beside the code they check.

use super::*;
use crate::base::html::spec::Value;

#[test]
fn new_keeps_the_kind_and_the_values() {
    let values: Values = vec![("name", Value::Text("get".to_string()))]
        .into_iter()
        .collect();
    let member = Member::new("method", values.clone());
    assert_eq!(member.kind, "method");
    assert_eq!(member.values, values);
}

#[test]
fn new_has_no_nested_members() {
    let member = Member::new("method", Values::default());
    assert!(member.children.is_empty());
}

#[test]
fn children_of_keeps_the_nested_members_of_one_kind_in_order() {
    let parent = Member::new("class", Values::default()).with_children(vec![
        Member::new("method", Values::default()),
        Member::new("field", Values::default()),
        Member::new("method", Values::default()),
    ]);
    assert_eq!(parent.children_of("method").len(), 2);
    assert!(parent.children_of("class").is_empty());
}
