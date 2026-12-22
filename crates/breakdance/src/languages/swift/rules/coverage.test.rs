//! Unit tests for the Swift coverage of the complete comparison, kept beside the code they check.

use super::*;
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::field::{Field, FieldChange};
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// A public class with the given qualified name and modifier words.
fn shaped(qualified: &str, modifiers: &[&str]) -> Symbol {
    shaped_as(qualified, "Class", modifiers)
}

/// A public symbol of `kind` with the given qualified name and modifier words.
fn shaped_as(qualified: &str, kind: &str, modifiers: &[&str]) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: qualified
            .rsplit(['.', '#'])
            .next()
            .unwrap_or(qualified)
            .into(),
        kind: Some(kind.into()),
        source_kind: kind.to_lowercase(),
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
    Swift::safe(&found, pair)
}

#[test]
fn a_public_class_that_becomes_final_is_breaking_even_when_it_was_not_open() {
    let old = vec![shaped("m.Base", &[])];
    let new = vec![shaped("m.Base", &["final"])];
    assert!(!judged(old, new, "m.Base", Field::ModifierAdded));
}

#[test]
fn a_public_method_that_becomes_final_is_safe_when_it_was_not_open() {
    let old = vec![shaped_as("m.Base.run()", "Method", &[])];
    let new = vec![shaped_as("m.Base.run()", "Method", &["final"])];
    assert!(judged(old, new, "m.Base.run()", Field::ModifierAdded));
}

#[test]
fn an_open_class_that_becomes_final_is_still_breaking() {
    let old = vec![shaped("m.Base", &["open"])];
    let new = vec![shaped("m.Base", &["final"])];
    assert!(!judged(old, new, "m.Base", Field::ModifierAdded));
}

#[test]
fn a_symbol_that_gains_a_modifier_other_than_final_is_still_breaking() {
    let old = vec![shaped("m.Base", &[])];
    let new = vec![shaped("m.Base", &["static"])];
    assert!(!judged(old, new, "m.Base", Field::ModifierAdded));
}
