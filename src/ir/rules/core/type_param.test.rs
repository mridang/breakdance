//! Unit tests for `type_param`, kept beside the code they check.

use super::*;

fn param(bounds: &[&str]) -> TypeParam {
    TypeParam::new("T".into(), bounds.iter().map(|b| b.to_string()).collect())
}

#[test]
fn a_new_bound_is_a_gained_bound() {
    assert!(param(&["IComparable", "new()"]).gained_bound_over(&param(&["IComparable"])));
}

#[test]
fn the_same_or_fewer_bounds_are_not_a_gained_bound() {
    assert!(!param(&["IComparable"]).gained_bound_over(&param(&["IComparable"])));
    assert!(!param(&[]).gained_bound_over(&param(&["IComparable"])));
}
