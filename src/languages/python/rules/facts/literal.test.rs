//! Unit tests for `literal`, kept beside the code they check.

use super::*;

#[test]
fn a_number_written_in_another_base_is_the_same_value() {
    assert!(!Literal::changed("2", "0x2"));
}

#[test]
fn a_different_number_is_a_change() {
    assert!(Literal::changed("1", "2"));
}

#[test]
fn a_different_string_is_a_change() {
    assert!(Literal::changed("'a'", "\"b\""));
}

#[test]
fn a_value_that_is_not_a_literal_is_never_a_change() {
    assert!(!Literal::changed("auto()", "1"));
}

#[test]
fn a_number_and_a_string_are_not_compared() {
    assert!(!Literal::changed("1", "'1'"));
}
