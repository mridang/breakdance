//! Unit tests for `discriminant_value`, kept beside the code they check.

use super::*;

/// The number a discriminant written as `text` reads as.
fn number(text: &str) -> Option<i128> {
    DiscriminantValue { text }.number()
}

#[test]
fn a_decimal_value_reads_as_its_number() {
    assert_eq!(number("2"), Some(2));
}

#[test]
fn a_negative_value_reads_with_its_sign() {
    assert_eq!(number("-5"), Some(-5));
}

#[test]
fn hex_octal_and_binary_values_read_in_their_base() {
    assert_eq!(number("0x10"), Some(16));
    assert_eq!(number("0o17"), Some(15));
    assert_eq!(number("0b101"), Some(5));
}

#[test]
fn underscore_separators_are_ignored() {
    assert_eq!(number("1_000"), Some(1000));
}

#[test]
fn a_constant_expression_has_no_number() {
    assert_eq!(number("1 << 2"), None);
    assert_eq!(number("MAX"), None);
}
