//! Unit tests for the constant folding, kept beside the code they check.

use super::*;

#[test]
fn an_expression_folds_to_its_value() {
    assert_eq!(integer("2 * 3").as_deref(), Some("6"));
    assert_eq!(integer("1 + 2 * 3").as_deref(), Some("7"));
    assert_eq!(integer("(1 + 2) * 3").as_deref(), Some("9"));
    assert_eq!(integer("1 << 10").as_deref(), Some("1024"));
    assert_eq!(integer("-(4 - 6)").as_deref(), Some("2"));
    assert_eq!(integer("7 / 2").as_deref(), Some("3"));
    assert_eq!(integer("-7 / 2").as_deref(), Some("-3"));
    assert_eq!(integer("0xff &^ 0xf").as_deref(), Some("240"));
}

#[test]
fn a_literal_folds_to_decimal() {
    assert_eq!(integer("0x10").as_deref(), Some("16"));
    assert_eq!(integer("0b101").as_deref(), Some("5"));
    assert_eq!(integer("0o17").as_deref(), Some("15"));
    assert_eq!(integer("017").as_deref(), Some("15"));
    assert_eq!(integer("1_000").as_deref(), Some("1000"));
    assert_eq!(integer("0").as_deref(), Some("0"));
}

#[test]
fn a_different_value_folds_differently() {
    assert_ne!(integer("2 * 3"), integer("2 * 4"));
    assert_ne!(integer("2 * 3"), integer("7"));
}

#[test]
fn text_that_is_not_an_integer_expression_stays() {
    for text in [
        "\"a\" + \"b\"",
        "1.5 * 2",
        "time.Second * 2",
        "1 / 0",
        "'a'",
        "",
        "1 +",
        "(1 + 2",
        "1 2",
        "true",
    ] {
        assert_eq!(integer(text), None, "{text}");
    }
}
