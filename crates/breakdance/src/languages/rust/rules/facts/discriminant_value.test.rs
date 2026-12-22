//! Unit tests for `discriminant_value`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use std::collections::{HashMap, HashSet};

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

/// A variant of the enum `pkg::E` with the written discriminant, when it has one.
fn variant(name: &str, value: Option<&str>) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: format!("pkg::E::{name}"),
        name: name.into(),
        kind: None,
        source_kind: "enum_case".into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: Some("pkg::E".into()),
        value: value.map(String::from),
        type_text: None,
        file: None,
        line: None,
    };
    Symbol::new(row, None, false, Vec::new())
}

/// The side that declares the variants.
fn side(variants: Vec<Symbol>) -> Side {
    Side::new(variants, HashSet::new(), HashMap::new())
}

/// The discriminant of the variant `name` in the enum written as `written`.
fn resolved(written: &[(&str, Option<&str>)], name: &str) -> Option<i128> {
    let side = side(written.iter().map(|(n, v)| variant(n, *v)).collect());
    let target = side.get(&format!("pkg::E::{name}")).unwrap();
    DiscriminantValue::resolved(&side, target)
}

#[test]
fn variants_without_a_written_discriminant_count_from_zero() {
    let written = [("A", None), ("B", None)];
    assert_eq!(resolved(&written, "A"), Some(0));
    assert_eq!(resolved(&written, "B"), Some(1));
}

#[test]
fn a_variant_after_a_written_discriminant_is_one_more() {
    let written = [
        ("A", Some("5")),
        ("B", None),
        ("C", Some("0x10")),
        ("D", None),
    ];
    assert_eq!(resolved(&written, "B"), Some(6));
    assert_eq!(resolved(&written, "D"), Some(17));
}

#[test]
fn a_discriminant_that_is_not_a_number_has_no_value() {
    let written = [("A", Some("1 << 2")), ("B", None)];
    assert_eq!(resolved(&written, "B"), None);
}
