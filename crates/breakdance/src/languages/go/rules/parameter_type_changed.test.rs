//! Unit tests for the PARAMETER_TYPE_CHANGED rule, kept beside the code they check.

use super::*;
use crate::ir::rule::Finding;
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

/// The findings the rule reports for the old and the new function, each checked for its facts.
fn findings(old: Symbol, new: Symbol) -> Vec<Finding> {
    let change = Change::of(side(old), side(new));
    ParameterTypeChanged::hits(&change)
        .into_iter()
        .map(|hit| {
            let finding = hit.into_finding(&ParameterTypeChanged::SPEC);
            assert!(
                finding.facts.missing().is_empty(),
                "{:?}",
                finding.facts.missing()
            );
            assert!(
                ParameterTypeChanged::SPEC
                    .codes
                    .contains(&finding.facts.code)
            );
            finding
        })
        .collect()
}

/// The messages of the findings the rule reports for the old and the new function.
fn messages(old: Symbol, new: Symbol) -> Vec<String> {
    findings(old, new)
        .into_iter()
        .map(|finding| finding.message)
        .collect()
}

#[test]
fn a_parameter_that_becomes_variadic_is_reported() {
    let old = function("m.Join", "int", "positional");
    let new = function("m.Join", "int", "variadic");
    assert_eq!(
        messages(old, new),
        ["The parameter a of the function Join is now passed as variadic, not positional. Calls written for the old form can fail.".to_string()]
    );
}

#[test]
fn a_parameter_whose_type_changes_is_reported() {
    let old = function("m.F", "int", "positional");
    let new = function("m.F", "string", "positional");
    assert_eq!(
        messages(old, new),
        ["The parameter a of the function F changed from int to string. Code written for the old type can fail.".to_string()]
    );
}

#[test]
fn an_unchanged_parameter_is_not_reported() {
    let old = function("m.F", "int", "positional");
    let new = function("m.F", "int", "positional");
    assert!(messages(old, new).is_empty());
}

#[test]
fn a_parameter_that_becomes_variadic_is_a_passing_change_with_its_kinds() {
    let old = function("m.Join", "int", "positional");
    let new = function("m.Join", "int", "variadic");
    let facts = &findings(old, new)[0].facts;
    assert_eq!(facts.code, Code::ParameterPassingChanged);
    assert_eq!(facts.before.as_deref(), Some("positional"));
    assert_eq!(facts.after.as_deref(), Some("variadic"));
}

#[test]
fn a_parameter_whose_type_changes_is_a_type_change_with_its_types() {
    let old = function("m.F", "int", "positional");
    let new = function("m.F", "string", "positional");
    let facts = &findings(old, new)[0].facts;
    assert_eq!(facts.code, Code::ParameterTypeChanged);
    assert_eq!(facts.parameter.as_deref(), Some("a"));
    assert_eq!(facts.before.as_deref(), Some("int"));
    assert_eq!(facts.after.as_deref(), Some("string"));
}
