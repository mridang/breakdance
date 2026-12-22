//! Unit tests for `compat`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::side::Side;
use std::collections::HashMap;

/// A change between two sides that declare no types.
fn empty() -> Change {
    let side = || Side::new(Vec::new(), Default::default(), HashMap::new());
    Change::of(side(), side())
}

/// A change whose new side declares the public class `name`.
fn declaring(name: &str) -> Change {
    let row = SymbolRow {
        id: 1,
        qualified: name.into(),
        name: name.into(),
        kind: Some("Class".into()),
        source_kind: "class".into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: None,
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    let symbol = Symbol::new(row, None, false, Vec::new());
    let public = [name.to_string()].into_iter().collect();
    let side = Side::new(vec![symbol], public, HashMap::new());
    Change::of(
        Side::new(Vec::new(), Default::default(), HashMap::new()),
        side,
    )
}

#[test]
fn a_written_type_splits_into_its_raw_type_and_top_level_arguments() {
    assert_eq!(
        split("java.util.Map<java.lang.String, java.util.List<java.lang.Integer>>"),
        (
            "java.util.Map",
            vec!["java.lang.String", "java.util.List<java.lang.Integer>"]
        )
    );
    assert_eq!(split("int"), ("int", Vec::new()));
}

#[test]
fn a_wildcard_argument_gives_its_bound() {
    assert!(wildcard("? extends p.A", "extends"));
    assert!(!wildcard("? super p.A", "extends"));
    assert_eq!(bound("? extends p.A"), "p.A");
    assert_eq!(bound("p.A"), "p.A");
}

#[test]
fn a_listed_jdk_subtype_is_a_subtype_and_the_reverse_is_not() {
    let change = empty();
    assert!(is_subtype(&change, "java.lang.Integer", "java.lang.Number"));
    assert!(!is_subtype(
        &change,
        "java.lang.Number",
        "java.lang.Integer"
    ));
    assert!(is_subtype(
        &change,
        "java.util.List<? extends java.lang.Integer>",
        "java.util.List<? extends java.lang.Number>"
    ));
    assert!(!is_subtype(
        &change,
        "java.util.List<java.lang.Integer>",
        "java.util.List<java.lang.Number>"
    ));
}

#[test]
fn a_super_wildcard_flips_the_direction_of_its_bound() {
    let change = empty();
    assert!(is_subtype(
        &change,
        "java.util.List<? super java.lang.Number>",
        "java.util.List<? super java.lang.Integer>"
    ));
    assert!(!is_subtype(
        &change,
        "java.util.List<? super java.lang.Integer>",
        "java.util.List<? super java.lang.Number>"
    ));
}

#[test]
fn an_unlisted_class_type_is_unproven_and_a_listed_or_declared_one_is_not() {
    let change = declaring("p.Declared");
    assert!(return_unproven(&change, "a.Old", "b.New"));
    assert!(!return_unproven(&change, "a.Old", "p.Declared"));
    assert!(!return_unproven(
        &change,
        "java.lang.Number",
        "java.lang.Integer"
    ));
    assert!(!return_unproven(&change, "int", "b.New"));
    assert!(!return_unproven(&change, "T", "b.New"));
}

#[test]
fn generic_arguments_that_differ_beyond_their_wildcard_bounds_are_not_unproven() {
    let change = empty();
    assert!(return_unproven(
        &change,
        "a.Box<? extends a.X>",
        "a.Box<? extends b.Y>"
    ));
    assert!(!return_unproven(&change, "a.Box<a.X>", "a.Box<b.Y>"));
}

#[test]
fn a_plain_argument_fits_a_super_wildcard_of_itself_or_a_subtype() {
    let change = empty();
    assert!(contained(&change, "T", "? super T"));
    assert!(contained(
        &change,
        "java.lang.Number",
        "? super java.lang.Integer"
    ));
    assert!(!contained(
        &change,
        "java.lang.Integer",
        "? super java.lang.Number"
    ));
}
