//! Unit tests for the TYPE_INTERFACE_REMOVED rule, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// A public symbol of the given source kind that embeds the named interfaces.
fn symbol(qualified: &str, source_kind: &str, embedded: &[&str]) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: qualified.into(),
        kind: None,
        source_kind: source_kind.into(),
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
    let shape = Shape::new(BTreeSet::new(), Vec::new(), Vec::new(), BTreeMap::new())
        .with_supertype_names(embedded.iter().map(|name| name.to_string()).collect());
    Symbol::new(row, Some(None), false, Vec::new()).with_shape(shape)
}

/// A side of an interface `Combined` that embeds `Sizer` and declares `own`, the interface
/// `Sizer` with `Size`, and two structs: `Sized` with `Size` and `Plain` with no method.
fn side(own: &[&str]) -> Side {
    side_with(own, &["Size"])
}

/// The same side, where `Sized` has the methods `sized`.
fn side_with(own: &[&str], sized: &[&str]) -> Side {
    let symbols = vec![
        symbol("Combined", "interface", &["Sizer"]),
        symbol("Sizer", "interface", &[]),
        symbol("Sized", "struct", &[]),
        symbol("Plain", "struct", &[]),
    ];
    let public: HashSet<String> = symbols.iter().map(|s| s.qualified().to_string()).collect();
    let set = |names: &[&str]| names.iter().map(|n| n.to_string()).collect();
    let methods: HashMap<String, BTreeSet<String>> = HashMap::from([
        ("Sizer".to_string(), set(&["Size"])),
        ("Sized".to_string(), set(sized)),
        ("Combined".to_string(), set(own)),
    ]);
    Side::new(symbols, public, methods)
}

/// The messages of the findings the rule reports for the two sides.
fn messages(old: Side, new: Side) -> Vec<String> {
    let change = Change::of(old, new);
    TypeInterfaceRemoved::hits(&change)
        .into_iter()
        .map(|hit| hit.into_finding(&TypeInterfaceRemoved::SPEC).message)
        .collect()
}

#[test]
fn a_method_added_to_an_interface_that_embeds_another_loses_no_type_that_did_not_change() {
    let found = messages(side(&[]), side(&["Extra"]));
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_type_that_lost_the_method_of_the_embedded_interface_no_longer_implements_it() {
    let found = messages(side(&[]), side_with(&[], &[]));
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found.iter().all(|m| m.contains("Sized")), "{found:?}");
}

#[test]
fn a_type_that_lost_a_method_while_the_interface_gained_one_no_longer_implements_it() {
    let found = messages(side(&[]), side_with(&["Extra"], &[]));
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found.iter().all(|m| m.contains("Sized")), "{found:?}");
}

#[test]
fn an_unchanged_interface_that_embeds_another_reports_nothing() {
    assert!(messages(side(&[]), side(&[])).is_empty());
}
