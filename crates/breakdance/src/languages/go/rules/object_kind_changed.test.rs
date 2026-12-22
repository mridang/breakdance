//! Unit tests for the OBJECT_KIND_CHANGED rule, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use std::collections::{HashMap, HashSet};

/// A public symbol `m.F` of the given source kind.
fn symbol(source_kind: &str) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "m.F".into(),
        name: "F".into(),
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
    Symbol::new(row, Some(None), false, Vec::new())
}

/// A side holding the one public symbol.
fn side(source_kind: &str) -> Side {
    let public: HashSet<String> = ["m.F".to_string()].into_iter().collect();
    Side::new(vec![symbol(source_kind)], public, HashMap::new())
}

/// The messages of the findings the rule reports for the two kinds.
fn messages(old: &str, new: &str) -> Vec<String> {
    let change = Change::of(side(old), side(new));
    ObjectKindChanged::hits(&change)
        .into_iter()
        .map(|hit| hit.into_finding(&ObjectKindChanged::SPEC).message)
        .collect()
}

#[test]
fn a_function_that_becomes_a_variable_is_reported() {
    assert_eq!(messages("function", "variable").len(), 1);
}

#[test]
fn a_symbol_that_keeps_its_kind_is_not_reported() {
    assert!(messages("function", "function").is_empty());
}
