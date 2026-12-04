//! Breaking-change rule tests for the .NET adapter.

use crate::common::builders::*;
use crate::common::rules::*;

#[test]
fn a_field_that_becomes_readonly_is_readonly_added() {
    let old = with_field(&[], None);
    let new = with_field(&["readonly"], None);
    assert_eq!(
        only_one(&of("MEMBER_READONLY_ADDED", &old, &new)).symbol,
        format!("{CLIENT}#LIMIT")
    );
    assert!(of("MEMBER_READONLY_ADDED", &new, &old).is_empty());
}

#[test]
fn a_const_whose_value_changes_is_constant_value_changed() {
    let old = with_field(&["const"], Some("1"));
    let new = with_field(&["const"], Some("2"));
    assert_eq!(of("CONSTANT_VALUE_CHANGED", &old, &new).len(), 1);
    assert!(of("CONSTANT_VALUE_CHANGED", &old, &old).is_empty());
}
