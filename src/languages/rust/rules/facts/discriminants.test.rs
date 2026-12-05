//! Unit tests for `discriminants`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use std::collections::{BTreeSet, HashMap, HashSet};

/// A symbol with the given id, source kind, parent, modifiers and supertype relations.
fn symbol(
    id: i64,
    qualified: &str,
    source_kind: &str,
    parent: Option<&str>,
    mods: &[&str],
    implements: &[&str],
) -> Symbol {
    let row = SymbolRow {
        id,
        qualified: qualified.into(),
        name: qualified.rsplit("::").next().unwrap().into(),
        kind: None,
        source_kind: source_kind.into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: parent.map(String::from),
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    let relations = implements
        .iter()
        .map(|t| ("implements".to_string(), t.to_string()))
        .collect();
    let shape = Shape::new(
        mods.iter().map(|m| m.to_string()).collect::<BTreeSet<_>>(),
        relations,
        Vec::new(),
        Default::default(),
    );
    Symbol::new(row, None, false, Vec::new()).with_shape(shape)
}

/// A side holding one enum `E` with the variants and fields given.
fn side(symbols: Vec<Symbol>) -> Side {
    let public: HashSet<String> = symbols.iter().map(|s| s.qualified().to_string()).collect();
    Side::new(symbols, public, HashMap::new())
}

/// The enum `E` with two unit variants and an empty tuple variant is defined.
#[test]
fn a_fieldless_enum_with_no_impls_has_defined_discriminants() {
    let s = side(vec![
        symbol(1, "E", "enum", None, &[], &[]),
        symbol(2, "E::A", "enum_case", Some("E"), &[], &[]),
        symbol(3, "E::T", "enum_case", Some("E"), &[], &[]),
    ]);
    let e = s.get("E").unwrap();
    assert!(Discriminants::of(&s, e).defined());
}

/// A variant with a field, a `Drop` impl and a non-exhaustive variant each undefine the
/// discriminants, and each names its own cause.
#[test]
fn each_cause_undefines_the_discriminants_and_names_itself() {
    let s = side(vec![
        symbol(1, "E", "enum", None, &[], &["std::ops::Drop"]),
        symbol(2, "E::F", "enum_case", Some("E"), &[], &[]),
        symbol(3, "E::F.0", "field", Some("E::F"), &[], &[]),
        symbol(4, "E::N", "enum_case", Some("E"), &["non_exhaustive"], &[]),
    ]);
    let e = s.get("E").unwrap();
    assert_eq!(
        Discriminants::of(&s, e).causes(),
        vec![
            "an impl of Drop",
            "a variant with fields",
            "a non_exhaustive variant"
        ]
    );
    assert!(!Discriminants::of(&s, e).defined());
}

/// A field of a variant of another enum does not undefine this enum's discriminants.
#[test]
fn a_field_of_another_enum_does_not_count() {
    let s = side(vec![
        symbol(1, "E", "enum", None, &[], &[]),
        symbol(2, "E::A", "enum_case", Some("E"), &[], &[]),
        symbol(3, "Other::F.0", "field", Some("Other::F"), &[], &[]),
    ]);
    let e = s.get("E").unwrap();
    assert!(Discriminants::of(&s, e).defined());
}
