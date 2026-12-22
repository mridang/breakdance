//! Unit tests for `constant_value`, kept beside the code they check.

use super::*;

#[test]
fn a_literal_and_the_placeholder_that_evaluates_to_it_are_the_same() {
    assert!(same_value("6", "_; // 6u32"));
    assert!(same_value("_; // 6u32", "6"));
}

#[test]
fn a_literal_that_differs_from_the_evaluated_value_is_not_the_same() {
    assert!(!same_value("7", "_; // 6u32"));
    assert!(!same_value("_; // 6u32", "_; // 8u32"));
}

#[test]
fn two_placeholders_with_the_same_evaluated_value_are_the_same() {
    assert!(same_value("_; // 6u32", "_; // 6u32"));
    assert!(same_value("_; // 6u32", "_; // 6u64"));
}

#[test]
fn two_literals_that_differ_are_not_the_same() {
    assert!(!same_value("1", "2"));
    assert!(!same_value("\"a\"", "\"b\""));
}

#[test]
fn a_number_is_the_same_in_any_radix_with_or_without_separators_and_suffix() {
    assert!(same_value("0xFF", "_; // 255u8"));
    assert!(same_value("1_000", "_; // 1000u32"));
    assert!(same_value("0b101", "5"));
    assert!(same_value("6u32", "6"));
}

#[test]
fn a_negative_value_keeps_its_sign() {
    assert!(same_value("-1", "_; // -1i32"));
    assert!(!same_value("1", "_; // -1i32"));
}

#[test]
fn a_float_is_compared_without_its_suffix() {
    assert!(same_value("1.5", "_; // 1.5f64"));
    assert!(!same_value("1.5", "_; // 2.5f64"));
}

#[test]
fn a_hex_literal_ending_in_f32_keeps_its_digits() {
    assert!(same_value("0xf32", "_; // 3890u32"));
    assert!(!same_value("0xf32", "_; // 0u32"));
}

#[test]
fn a_text_value_is_compared_as_written() {
    assert!(same_value("\"abc\"", "_; // \"abc\""));
    assert!(!same_value("\"abc\"", "_; // \"abd\""));
}
