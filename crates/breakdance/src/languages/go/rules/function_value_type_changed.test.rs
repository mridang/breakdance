//! Unit tests for the FUNCTION_VALUE_TYPE_CHANGED rule, kept beside the code they check.

use super::*;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::type_param::TypeParam;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// A public symbol of the given source kind, with one parameter `p` of type `param`, the result
/// `returns`, and the type parameters `tparams` as `(name, bound)` pairs.
fn symbol(source_kind: &str, param: &str, returns: &str, tparams: &[(&str, &str)]) -> Symbol {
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
    let params = vec![Param::new(0, "p".into(), Some(param.into())).with_passing(
        false,
        "positional".into(),
        None,
    )];
    let tparams = tparams
        .iter()
        .map(|(name, bound)| TypeParam::new(name.to_string(), vec![bound.to_string()]))
        .collect();
    let shape = Shape::new(BTreeSet::new(), Vec::new(), tparams, BTreeMap::new());
    Symbol::new(row, Some(Some(returns.into())), false, params).with_shape(shape)
}

/// A side holding the one symbol, which is public.
fn side(symbol: Symbol) -> Side {
    let public: HashSet<String> = [symbol.qualified().to_string()].into_iter().collect();
    Side::new(vec![symbol], public, HashMap::new())
}

/// The details of the findings the rule reports for the old and the new symbol.
fn details(old: Symbol, new: Symbol) -> Vec<String> {
    let change = Change::of(side(old), side(new));
    FunctionValueTypeChanged::hits(&change)
        .into_iter()
        .map(|hit| {
            let finding = hit.into_finding(&FunctionValueTypeChanged::SPEC);
            assert!(finding.facts.missing().is_empty(), "{:?}", finding.facts);
            finding.message
        })
        .collect()
}

#[test]
fn a_channel_loses_a_direction_only_when_the_element_is_the_same() {
    assert!(narrowed("chan int", "<-chan int"));
    assert!(narrowed("chan int", "chan<- int"));
    assert!(!narrowed("<-chan int", "chan int"));
    assert!(!narrowed("chan int", "<-chan string"));
    assert!(!narrowed("chan int", "chan int"));
}

#[test]
fn a_parameter_that_narrowed_its_channel_is_reported_for_a_function() {
    let found = details(
        symbol("function", "chan int", "int", &[]),
        symbol("function", "<-chan int", "int", &[]),
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("parameter p"), "{found:?}");
}

#[test]
fn the_same_change_of_a_method_is_left_to_the_breaking_rules() {
    let found = details(
        symbol("method", "chan int", "int", &[]),
        symbol("method", "<-chan int", "int", &[]),
    );
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_parameter_that_widened_its_channel_is_not_reported() {
    let found = details(
        symbol("function", "<-chan int", "int", &[]),
        symbol("function", "chan int", "int", &[]),
    );
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_result_that_widened_its_channel_is_reported_and_one_that_narrowed_is_not() {
    let widened = details(
        symbol("function", "int", "<-chan int", &[]),
        symbol("function", "int", "chan int", &[]),
    );
    assert_eq!(widened.len(), 1, "{widened:?}");
    let narrowed = details(
        symbol("function", "int", "chan int", &[]),
        symbol("function", "int", "<-chan int", &[]),
    );
    assert!(narrowed.is_empty(), "{narrowed:?}");
}

#[test]
fn an_any_that_became_a_type_parameter_is_reported_only_when_it_is_constrained_by_any() {
    let open = details(
        symbol("function", "any", "any", &[]),
        symbol("function", "T", "T", &[("T", "any")]),
    );
    assert_eq!(open.len(), 2, "{open:?}");
    let closed = details(
        symbol("function", "any", "any", &[]),
        symbol("function", "T", "T", &[("T", "comparable")]),
    );
    assert!(closed.is_empty(), "{closed:?}");
}

#[test]
fn a_type_written_over_several_lines_compacts_to_the_same_text() {
    assert_eq!(
        compact("interface {\n\tM()\n\tN()\n}"),
        compact("interface{M(); N()}")
    );
    assert_ne!(compact("interface{M()}"), compact("interface{N()}"));
}
