//! Unit tests for the Rust coverage of the complete comparison, kept beside the code they check.

use super::*;
use crate::ir::rules::core::change::Change;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use std::collections::{HashMap, HashSet};

/// A public function named `run` with the given written result and modifiers.
fn callable(returns: Option<&str>, modifiers: &[&str]) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "pkg.run".into(),
        name: "run".into(),
        kind: None,
        source_kind: "function".into(),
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
    let shape = Shape::new(
        modifiers.iter().map(|m| m.to_string()).collect(),
        Default::default(),
        Vec::new(),
        Default::default(),
    );
    Symbol::new(row, Some(returns.map(String::from)), false, Vec::new()).with_shape(shape)
}

/// A side holding the symbols; every symbol here is public.
fn side(symbols: Vec<Symbol>) -> Side {
    let public: HashSet<String> = symbols.iter().map(|s| s.qualified().to_string()).collect();
    Side::new(symbols, public, HashMap::new())
}

/// Whether every field that differs for `run` between the two versions is safe.
fn all_safe(old: Symbol, new: Symbol) -> bool {
    let change = Change::of(side(vec![old]), side(vec![new]));
    let before = change.old().get("pkg.run").expect("old symbol");
    let after = change.new().get("pkg.run").expect("new symbol");
    let pair = SymbolPair {
        old: before,
        new: after,
    };
    FieldChange::between(before, after)
        .iter()
        .all(|field| Rust::safe(field, pair))
}

/// A bare `impl Future` that becomes an async unit callable has nothing to compare, so the change
/// is safe, as RETURN_TYPE_CHANGED leaves it.
#[test]
fn a_bare_impl_future_that_becomes_an_async_unit_callable_is_safe() {
    let old = callable(Some("impl Future"), &[]);
    let new = callable(None, &["async"]);
    assert!(all_safe(old, new));
}

/// An async callable and the non-async one that returns the same future are the same result.
#[test]
fn an_async_callable_and_the_future_it_returns_are_safe() {
    let old = callable(Some("impl Future<Output = u8>"), &[]);
    let new = callable(Some("u8"), &["async"]);
    assert!(all_safe(old, new));
}

/// An async callable that yields a different value than the future it replaces is still breaking.
#[test]
fn an_async_callable_that_yields_another_value_is_breaking() {
    let old = callable(Some("impl Future<Output = u8>"), &[]);
    let new = callable(Some("u16"), &["async"]);
    assert!(!all_safe(old, new));
}

/// A result that changes between two written types is still breaking.
#[test]
fn a_written_result_that_changes_type_is_breaking() {
    let old = callable(Some("u8"), &[]);
    let new = callable(Some("u16"), &[]);
    assert!(!all_safe(old, new));
}

/// A bare `impl Future` that becomes a written value, with neither side async, is still breaking,
/// because the rule compares the written results there.
#[test]
fn a_bare_impl_future_that_becomes_a_written_value_is_breaking() {
    let old = callable(Some("impl Future"), &[]);
    let new = callable(Some("u8"), &[]);
    assert!(!all_safe(old, new));
}
