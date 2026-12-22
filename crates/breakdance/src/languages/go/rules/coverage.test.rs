//! Unit tests for the Go coverage of the complete comparison, kept beside the code they check.

use super::*;
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// A public symbol with the given qualified name and modifier words.
fn shaped(qualified: &str, modifiers: &[&str]) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: qualified
            .rsplit(['.', '#'])
            .next()
            .unwrap_or(qualified)
            .into(),
        kind: None,
        source_kind: "type_alias".into(),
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
    let mods: BTreeSet<String> = modifiers.iter().map(|word| word.to_string()).collect();
    let shape = Shape::new(mods, Vec::new(), Vec::new(), BTreeMap::new());
    Symbol::new(row, Some(None), false, Vec::new()).with_shape(shape)
}

/// A side holding the symbols; every symbol here is public.
fn side(symbols: Vec<Symbol>) -> Side {
    let public: HashSet<String> = symbols.iter().map(|s| s.qualified().to_string()).collect();
    Side::new(symbols, public, HashMap::new())
}

/// Whether the safe check accepts the one field of the given kind that differs for the symbol
/// `name` between the old and the new version. The field must differ, or the check panics.
fn judged(old: Vec<Symbol>, new: Vec<Symbol>, name: &str, field: Field) -> bool {
    let change = Change::of(side(old), side(new));
    let before = change.base().get(name).expect("old symbol");
    let after = change.head().get(name).expect("new symbol");
    let found = FieldChange::between(before, after)
        .into_iter()
        .find(|change| *change.field() == field)
        .expect("the field differs");
    let pair = SymbolPair {
        old: before,
        new: after,
    };
    Go::safe(&found, pair)
}

#[test]
fn a_defined_type_that_becomes_an_alias_is_safe() {
    let added = judged(
        vec![shaped("m.C", &["defined"])],
        vec![shaped("m.C", &["alias"])],
        "m.C",
        Field::ModifierAdded,
    );
    let removed = judged(
        vec![shaped("m.C", &["defined"])],
        vec![shaped("m.C", &["alias"])],
        "m.C",
        Field::ModifierRemoved,
    );
    assert!(added && removed);
}

#[test]
fn an_alias_that_becomes_a_defined_type_is_still_breaking() {
    let added = judged(
        vec![shaped("m.B", &["alias"])],
        vec![shaped("m.B", &["defined"])],
        "m.B",
        Field::ModifierAdded,
    );
    let removed = judged(
        vec![shaped("m.B", &["alias"])],
        vec![shaped("m.B", &["defined"])],
        "m.B",
        Field::ModifierRemoved,
    );
    assert!(!added && !removed);
}

#[test]
fn a_pointer_receiver_that_becomes_a_value_receiver_is_safe() {
    let old = vec![shaped("m.T.P", &["pointer-receiver"])];
    let new = vec![shaped("m.T.P", &[])];
    assert!(judged(old, new, "m.T.P", Field::ModifierRemoved));
}

#[test]
fn a_value_receiver_that_becomes_a_pointer_receiver_is_still_breaking() {
    let old = vec![shaped("m.T.V", &[])];
    let new = vec![shaped("m.T.V", &["pointer-receiver"])];
    assert!(!judged(old, new, "m.T.V", Field::ModifierAdded));
}

#[test]
fn an_interface_that_becomes_sealed_is_still_breaking() {
    let old = vec![shaped("m.I", &[])];
    let new = vec![shaped("m.I", &["sealed"])];
    assert!(!judged(old, new, "m.I", Field::ModifierAdded));
}

#[test]
fn a_finding_about_a_type_as_a_whole_does_not_explain_its_members() {
    for rule in [
        "TYPE_INTERFACE_REMOVED",
        "INTERFACE_METHOD_ADDED",
        "STRUCT_FIELD_ADDED",
        "STRUCT_NOT_COMPARABLE",
        "STRUCT_TAG_NAME_CHANGED",
        "PROMOTED_FIELD_AMBIGUOUS",
    ] {
        assert!(!Go::explains_members(rule), "{rule}");
    }
    assert!(Go::explains_members("OBJECT_KIND_CHANGED"));
    assert!(Go::explains_members("OBJECT_DECLARATION_REMOVED"));
}
