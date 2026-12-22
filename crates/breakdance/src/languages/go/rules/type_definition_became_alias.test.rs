//! Unit tests for the TYPE_DEFINITION_BECAME_ALIAS rule, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// A side with the public type `m.T` of `int` with the modifier word.
fn side(word: &str) -> Side {
    let row = SymbolRow {
        id: 1,
        qualified: "m.T".into(),
        name: "T".into(),
        kind: None,
        source_kind: "type_alias".into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: None,
        value: None,
        type_text: Some("int".into()),
        file: None,
        line: None,
    };
    let modifiers = BTreeSet::from([word.to_string()]);
    let shape = Shape::new(modifiers, Vec::new(), Vec::new(), BTreeMap::new());
    let symbol = Symbol::new(row, Some(None), false, Vec::new()).with_shape(shape);
    let public: HashSet<String> = ["m.T".to_string()].into_iter().collect();
    Side::new(vec![symbol], public, HashMap::new())
}

/// The number of findings for the old and new modifier word.
fn found(old: &str, new: &str) -> usize {
    TypeDefinitionBecameAlias::hits(&Change::of(side(old), side(new))).len()
}

#[test]
fn a_defined_type_that_becomes_an_alias_is_reported() {
    assert_eq!(found("defined", "alias"), 1);
}

#[test]
fn the_other_directions_and_unchanged_types_are_not_reported() {
    assert_eq!(found("alias", "defined"), 0);
    assert_eq!(found("alias", "alias"), 0);
    assert_eq!(found("defined", "defined"), 0);
}
