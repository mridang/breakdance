//! Unit tests for the INTERFACE_TYPE_SET_NARROWED rule, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::side::Side;
use std::collections::{BTreeMap, HashMap, HashSet};

/// A public interface `m.N` with the given type set text, if any.
fn side(set: Option<&str>) -> Side {
    let row = SymbolRow {
        id: 1,
        qualified: "m.N".into(),
        name: "N".into(),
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
    let attributes: BTreeMap<String, String> = set
        .map(|set| ("ext.typeSet".to_string(), format!("{set:?}")))
        .into_iter()
        .collect();
    let shape = Shape::new(BTreeSet::new(), Vec::new(), Vec::new(), attributes);
    let symbol = Symbol::new(row, Some(None), false, Vec::new()).with_shape(shape);
    let public: HashSet<String> = ["m.N".to_string()].into_iter().collect();
    Side::new(vec![symbol], public, HashMap::new())
}

/// The number of findings for the old and new type set.
fn found(old: Option<&str>, new: Option<&str>) -> usize {
    InterfaceTypeSetNarrowed::hits(&Change::of(side(old), side(new))).len()
}

#[test]
fn a_type_set_that_loses_a_term_is_reported() {
    assert_eq!(found(Some("~int | ~string"), Some("~int")), 1);
}

#[test]
fn a_type_set_that_gains_a_term_or_stays_is_not_reported() {
    assert_eq!(found(Some("~int"), Some("~int | ~string")), 0);
    assert_eq!(found(Some("~int"), Some("~int")), 0);
}

#[test]
fn a_type_set_that_gains_a_line_is_reported_and_one_that_drops_a_line_is_not() {
    assert_eq!(
        found(Some("~int | ~string"), Some("~int | ~string ; ~int")),
        1
    );
    assert_eq!(found(Some("~int ; ~int | ~string"), Some("~int")), 0);
}

#[test]
fn an_interface_without_a_type_set_is_not_reported() {
    assert_eq!(found(None, Some("~int")), 0);
}
