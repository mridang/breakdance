//! Unit tests for `change`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;

fn function(returns: Option<&str>) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "pkg.Count".into(),
        name: "Count".into(),
        kind: None,
        source_kind: "function".into(),
        visibility: Some("public".into()),
        parent_id: None,
        parent_name: None,
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    Symbol::new(row, Some(returns.map(String::from)), false, Vec::new())
}

fn return_change(before: Option<&str>, after: Option<&str>) -> Option<String> {
    let (old, new) = (function(before), function(after));
    SymbolPair {
        old: &old,
        new: &new,
    }
    .return_change()
}

#[test]
fn an_unchanged_return_type_is_not_a_change() {
    assert_eq!(return_change(Some("int"), Some("int")), None);
}

#[test]
fn a_changed_return_type_is_shown_as_old_to_new() {
    assert_eq!(
        return_change(Some("int"), Some("int64")),
        Some("int -> int64".to_string())
    );
}

#[test]
fn a_dropped_return_type_is_shown_as_none() {
    assert_eq!(
        return_change(Some("int"), None),
        Some("int -> (none)".to_string())
    );
}

#[test]
fn a_symbol_that_never_returned_anything_is_not_a_change() {
    assert_eq!(return_change(None, Some("int")), None);
}
