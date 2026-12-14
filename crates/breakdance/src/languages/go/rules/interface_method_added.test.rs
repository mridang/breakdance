//! Unit tests for the INTERFACE_METHOD_ADDED rule, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// A public interface with the given qualified name, optionally sealed.
fn interface(qualified: &str, sealed: bool) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: qualified.rsplit('.').next().unwrap_or(qualified).into(),
        kind: None,
        source_kind: "interface".into(),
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
    let modifiers: BTreeSet<String> = sealed.then(|| "sealed".to_string()).into_iter().collect();
    let shape = Shape::new(modifiers, Vec::new(), Vec::new(), BTreeMap::new());
    Symbol::new(row, Some(None), false, Vec::new()).with_shape(shape)
}

/// A side holding the interface, with the methods each interface declares.
fn side(symbol: Symbol, methods: &[&str]) -> Side {
    let name = symbol.qualified().to_string();
    let public: HashSet<String> = [name.clone()].into_iter().collect();
    let set: BTreeSet<String> = methods.iter().map(|m| m.to_string()).collect();
    Side::new(vec![symbol], public, HashMap::from([(name, set)]))
}

/// The messages of the findings the rule reports for the old and the new interface.
fn messages(old: Side, new: Side) -> Vec<String> {
    let change = Change::of(old, new);
    InterfaceMethodAdded::hits(&change)
        .into_iter()
        .map(|hit| hit.into_finding(&InterfaceMethodAdded::SPEC).message)
        .collect()
}

#[test]
fn an_open_interface_that_gains_a_method_is_reported() {
    let old = side(interface("m.I", false), &["Read"]);
    let new = side(interface("m.I", false), &["Read", "Flush"]);
    assert_eq!(
        messages(old, new),
        ["m.I now requires the method Flush. Every implementation must add it.".to_string()]
    );
}

#[test]
fn a_sealed_interface_that_gains_a_method_is_not_reported() {
    let old = side(interface("m.I", true), &["m"]);
    let new = side(interface("m.I", true), &["m", "Flush"]);
    assert!(messages(old, new).is_empty());
}
