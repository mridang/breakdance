//! Unit tests for `symbol`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;

fn row(source_kind: &str, value: Option<&str>) -> SymbolRow {
    SymbolRow {
        id: 1,
        qualified: "pkg.Name".into(),
        name: "Name".into(),
        kind: None,
        source_kind: source_kind.into(),
        visibility: Some("public".into()),
        parent_id: None,
        parent_name: None,
        value: value.map(String::from),
        type_text: None,
        file: None,
        line: None,
    }
}

#[test]
fn display_kind_falls_back_to_the_source_kind() {
    let symbol = Symbol::new(row("struct", None), None, false, Vec::new());
    assert_eq!(symbol.display_kind(), "struct");
}

#[test]
fn an_empty_value_is_recorded_as_no_value() {
    let symbol = Symbol::new(row("constant", Some("")), None, false, Vec::new());
    assert_eq!(symbol.value(), None);
}

#[test]
fn only_functions_and_methods_take_parameters() {
    let method = Symbol::new(row("method", None), None, false, Vec::new());
    let struct_ = Symbol::new(row("struct", None), None, false, Vec::new());
    assert!(method.is_function_or_method());
    assert!(!struct_.is_function_or_method());
}

#[test]
fn describe_params_from_lists_the_tail_in_order() {
    let params = vec![
        Param::new(0, "a".into(), Some("int".into())),
        Param::new(1, "b".into(), Some("string".into())),
    ];
    let symbol = Symbol::new(row("function", None), None, false, params);
    assert_eq!(symbol.describe_params_from(1), "b: string");
}
