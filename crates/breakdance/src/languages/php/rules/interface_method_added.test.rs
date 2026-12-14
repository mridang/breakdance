//! Unit tests for the PHP INTERFACE_METHOD_ADDED rule, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::side::Side;
use std::collections::{HashMap, HashSet};

/// A public symbol of the given kind, under the given parent when it has one.
fn symbol(kind: &str, qualified: &str, parent: Option<&str>) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: qualified
            .rsplit(['\\', '#'])
            .next()
            .unwrap_or(qualified)
            .into(),
        kind: Some(kind.into()),
        source_kind: kind.to_ascii_lowercase(),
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
    Symbol::new(row, Some(None), false, Vec::new())
}

/// A side holding the given symbols, all of them public.
fn side(symbols: Vec<Symbol>) -> Side {
    let public: HashSet<String> = symbols.iter().map(|s| s.qualified().to_string()).collect();
    Side::new(symbols, public, HashMap::new())
}

/// The messages of the findings the rule reports for the old and the new side.
fn messages(old: Side, new: Side) -> Vec<String> {
    let change = Change::of(old, new);
    InterfaceMethodAdded::hits(&change)
        .into_iter()
        .map(|hit| hit.into_finding(&InterfaceMethodAdded::SPEC).message)
        .collect()
}

#[test]
fn a_method_added_to_an_existing_interface_is_reported() {
    let old = side(vec![symbol("Interface", "Ns\\Store", None)]);
    let new = side(vec![
        symbol("Interface", "Ns\\Store", None),
        symbol("Method", "Ns\\Store#flush()", Some("Ns\\Store")),
    ]);
    assert_eq!(
        messages(old, new),
        [
            "Ns\\Store now requires the method flush(). Every implementation must add it."
                .to_string()
        ]
    );
}

#[test]
fn a_method_of_an_interface_that_is_new_is_not_reported() {
    let old = side(Vec::new());
    let new = side(vec![
        symbol("Interface", "Ns\\Printable", None),
        symbol("Method", "Ns\\Printable#describe()", Some("Ns\\Printable")),
    ]);
    assert!(messages(old, new).is_empty());
}

#[test]
fn a_method_of_a_class_that_became_an_interface_is_not_reported() {
    let old = side(vec![symbol("Class", "Ns\\Store", None)]);
    let new = side(vec![
        symbol("Interface", "Ns\\Store", None),
        symbol("Method", "Ns\\Store#flush()", Some("Ns\\Store")),
    ]);
    assert!(messages(old, new).is_empty());
}

#[test]
fn a_method_added_to_a_class_is_not_reported() {
    let old = side(vec![symbol("Class", "Ns\\Repo", None)]);
    let new = side(vec![
        symbol("Class", "Ns\\Repo", None),
        symbol("Method", "Ns\\Repo#flush()", Some("Ns\\Repo")),
    ]);
    assert!(messages(old, new).is_empty());
}
