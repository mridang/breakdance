//! Unit tests for the RETURN_TYPE_CHANGED rule, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use std::collections::{HashMap, HashSet};

/// A public function with the given qualified name and return type, `None` for no result.
fn function(qualified: &str, returns: Option<&str>) -> Symbol {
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
    Symbol::new(row, Some(returns.map(String::from)), false, Vec::new())
}

/// A side holding the one symbol, which is public.
fn side(symbol: Symbol) -> Side {
    let public: HashSet<String> = [symbol.qualified().to_string()].into_iter().collect();
    Side::new(vec![symbol], public, HashMap::new())
}

/// The messages of the findings the rule reports for the old and the new function.
fn messages(old: Symbol, new: Symbol) -> Vec<String> {
    let change = Change::of(side(old), side(new));
    ReturnTypeChanged::hits(&change)
        .into_iter()
        .map(|hit| hit.into_finding(&ReturnTypeChanged::SPEC).message)
        .collect()
}

#[test]
fn a_function_that_gains_its_first_result_is_reported() {
    let old = function("m.F", None);
    let new = function("m.F", Some("bool"));
    assert_eq!(
        messages(old, new),
        [
            "The function F now returns bool, and returned nothing before. Code that calls it can fail."
                .to_string()
        ]
    );
}

#[test]
fn a_function_whose_result_type_changes_is_reported() {
    let old = function("m.F", Some("int"));
    let new = function("m.F", Some("string"));
    assert_eq!(
        messages(old, new),
        ["The function F now returns string, not int. Code that expects int fails.".to_string()]
    );
}

#[test]
fn a_function_with_no_result_in_either_version_is_not_reported() {
    let old = function("m.F", None);
    let new = function("m.F", None);
    assert!(messages(old, new).is_empty());
}
