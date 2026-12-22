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

#[test]
fn a_concatenation_of_strings_folds_to_one_literal() {
    assert_eq!(string("\"hel\" + \"lo\"").as_deref(), Some("\"hello\""));
    assert_eq!(string("\"hello\"").as_deref(), Some("\"hello\""));
    assert_eq!(string("\"a\" +\"b\"+ \"c\"").as_deref(), Some("\"abc\""));
    assert_eq!(string("\"a+\" + \"b\"").as_deref(), Some("\"a+b\""));
    assert_eq!(string("\"q\\\"\" + \"x\"").as_deref(), Some("\"q\\\"x\""));
}

#[test]
fn a_different_concatenation_folds_differently() {
    assert_ne!(string("\"hel\" + \"lo\""), string("\"hel\" + \"p\""));
    assert_ne!(string("\"hel\" + \"lo\""), string("\"world\""));
}

#[test]
fn text_that_is_not_a_string_concatenation_stays() {
    for text in [
        "",
        "\"a\" +",
        "\"a\" \"b\"",
        "`a` + x",
        "`a\u{1}b`",
        "\"a\" + x",
        "x",
        "\"a",
        "\"a\" * 2",
    ] {
        assert_eq!(string(text), None, "{text}");
    }
}

#[test]
fn a_raw_string_folds_to_the_interpreted_literal_of_its_text() {
    assert_eq!(string("`x`").as_deref(), Some("\"x\""));
    assert_eq!(string("`a\\b`").as_deref(), Some("\"a\\\\b\""));
    assert_eq!(
        string("`say \"hi\"`").as_deref(),
        Some("\"say \\\"hi\\\"\"")
    );
    assert_eq!(string("`a` + \"b\"").as_deref(), Some("\"ab\""));
    assert_eq!(string("`a\nb`"), string("\"a\\nb\""));
    assert_ne!(string("`a\\nb`"), string("\"a\\nb\""));
}

#[test]
fn a_float_expression_folds_to_its_decimal_value() {
    assert_eq!(float("1.0 / 2").as_deref(), Some("0.5"));
    assert_eq!(float("0.5").as_deref(), Some("0.5"));
    assert_eq!(float("0.50").as_deref(), Some("0.5"));
    assert_eq!(float("2 * 0.25").as_deref(), Some("0.5"));
    assert_eq!(float("(1 + 4.0) / 2").as_deref(), Some("2.5"));
    assert_eq!(float("1.0").as_deref(), Some("1.0"));
    assert_eq!(float("-1.5 + 1").as_deref(), Some("-0.5"));
    assert_eq!(float("1 / 2.0").as_deref(), Some("0.5"));
    assert_eq!(float("1 / 4 + 0.5").as_deref(), Some("0.5"));
    assert_ne!(float("1.0 / 2"), float("1.0 / 4"));
}

#[test]
fn text_that_is_not_a_float_expression_stays() {
    for text in [
        "", "1 / 2", "1.0 / 0", "1.0 / 3", "1e3", "x * 1.5", "1.5 +", "1.2.3", "math.Pi", "(1.5",
    ] {
        assert_eq!(float(text), None, "{text}");
    }
}
