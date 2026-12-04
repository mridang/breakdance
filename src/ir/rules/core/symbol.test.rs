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
        internal: false,
        deprecated: false,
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
fn value_text_keeps_an_empty_value_as_written() {
    let symbol = Symbol::new(row("constant", Some("")), None, false, Vec::new());
    assert_eq!(symbol.value_text(), Some(""));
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

#[test]
fn kind_visibility_and_modifiers_are_read_from_the_row_and_shape() {
    let protected = SymbolRow {
        kind: Some("Method".into()),
        visibility: Some("protected".into()),
        parent_name: Some("pkg.Owner".into()),
        ..row("method", None)
    };
    let shape = Shape::new(
        ["virtual".to_string()].into(),
        Default::default(),
        Vec::new(),
        Default::default(),
    );
    let symbol = Symbol::new(protected, None, false, Vec::new()).with_shape(shape);
    assert!(symbol.is_kind(SymbolKind::Method));
    assert_eq!(symbol.visibility(), Some(Visibility::Protected));
    assert_eq!(symbol.parent(), Some("pkg.Owner"));
    assert!(symbol.has_modifier("virtual"));
    assert!(!symbol.is_internal());
}

#[test]
fn param_named_finds_a_parameter_by_name() {
    let params = vec![Param::new(0, "a".into(), Some("int".into()))];
    let symbol = Symbol::new(row("function", None), None, false, params);
    assert_eq!(symbol.param_named("a").map(Param::position), Some(0));
    assert!(symbol.param_named("b").is_none());
}

#[test]
fn name_is_the_simple_name_of_the_row() {
    let symbol = Symbol::new(row("class", None), None, false, Vec::new());
    assert_eq!(symbol.name(), "Name");
}

#[test]
fn a_symbol_reads_its_name_and_deprecation_from_the_row() {
    let deprecated = SymbolRow {
        deprecated: true,
        ..row("function", None)
    };
    let symbol = Symbol::new(deprecated, None, false, Vec::new());
    assert_eq!(symbol.name(), "Name");
    assert!(symbol.is_deprecated());
    assert!(!Symbol::new(row("function", None), None, false, Vec::new()).is_deprecated());
}

#[test]
fn a_symbol_is_in_public_api_only_once_marked() {
    let symbol = Symbol::new(row("method", None), None, false, Vec::new());
    assert!(!symbol.in_public_api());
    assert!(symbol.with_public_api(true).in_public_api());
}

#[test]
fn kind_reads_the_mapped_kind_and_nothing_for_an_unmapped_one() {
    let mapped = SymbolRow {
        kind: Some("Class".into()),
        ..row("class", None)
    };
    let symbol = Symbol::new(mapped, None, false, Vec::new());
    let other = Symbol::new(row("other", None), None, false, Vec::new());
    assert_eq!(symbol.kind(), Some(SymbolKind::Class));
    assert_eq!(other.kind(), None);
}
