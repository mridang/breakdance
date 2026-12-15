//! Unit tests for `discardable_result_removed`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;

/// A public method whose signature returns `returns`, or whose signature has no return type.
fn method(returns: Option<&str>) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "Lib.Client.stop()".into(),
        name: "stop".into(),
        kind: Some("Method".into()),
        source_kind: "method".into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: Some("Lib.Client".into()),
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    Symbol::new(row, Some(returns.map(String::from)), false, Vec::new())
}

#[test]
fn a_callable_with_a_return_type_returns_a_value() {
    assert!(returns_value(&method(Some("Client"))));
    assert!(returns_value(&method(Some("Void?"))));
}

#[test]
fn a_callable_with_no_return_type_or_void_returns_nothing() {
    assert!(!returns_value(&method(None)));
    assert!(!returns_value(&method(Some("Void"))));
    assert!(!returns_value(&method(Some("()"))));
}
