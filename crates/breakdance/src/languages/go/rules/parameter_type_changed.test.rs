//! Unit tests for the PARAMETER_TYPE_CHANGED rule, kept beside the code they check.

use super::*;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use std::collections::{HashMap, HashSet};

/// A public function with one parameter of the given type and passing.
fn function(qualified: &str, ty: &str, kind: &str) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: qualified.into(),
        name: qualified.rsplit('.').next().unwrap_or(qualified).into(),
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
    let param = Param::new(0, "a".into(), Some(ty.into())).with_passing(
        kind == "variadic",
        kind.into(),
        None,
    );
    Symbol::new(row, Some(None), false, vec![param])
}

/// A side holding the one symbol, which is public.
fn side(symbol: Symbol) -> Side {
    let public: HashSet<String> = [symbol.qualified().to_string()].into_iter().collect();
    Side::new(vec![symbol], public, HashMap::new())
}

/// The messages of the findings the rule reports for the old and the new function.
fn messages(old: Symbol, new: Symbol) -> Vec<String> {
    let change = Change::of(side(old), side(new));
    ParameterTypeChanged::hits(&change)
        .into_iter()
        .map(|hit| hit.into_finding(&ParameterTypeChanged::SPEC).message)
        .collect()
}

#[test]
fn a_parameter_that_becomes_variadic_is_reported() {
    let old = function("m.Join", "int", "positional");
    let new = function("m.Join", "int", "variadic");
    assert_eq!(
        messages(old, new),
        ["public m.Join changed parameter a: positional -> variadic".to_string()]
    );
}

#[test]
fn a_parameter_whose_type_changes_is_reported() {
    let old = function("m.F", "int", "positional");
    let new = function("m.F", "string", "positional");
    assert_eq!(
        messages(old, new),
        ["public m.F changed parameter a: int -> string".to_string()]
    );
}

#[test]
fn an_unchanged_parameter_is_not_reported() {
    let old = function("m.F", "int", "positional");
    let new = function("m.F", "int", "positional");
    assert!(messages(old, new).is_empty());
}
