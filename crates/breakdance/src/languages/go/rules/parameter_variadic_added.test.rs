//! Unit tests for the PARAMETER_VARIADIC_ADDED rule, kept beside the code they check.

use super::*;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::side::Side;
use crate::ir::rules::core::symbol::Symbol;
use std::collections::{HashMap, HashSet};

/// A public function whose parameters are named `a`, `b`, ..., the last one variadic when asked.
fn function(count: usize, variadic_last: bool) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "m.Opt".into(),
        name: "Opt".into(),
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
    let params = (0..count)
        .map(|at| {
            let last = variadic_last && at + 1 == count;
            let kind = if last { "variadic" } else { "positional" };
            Param::new(at as i64, format!("p{at}"), Some("int".into())).with_passing(
                last,
                kind.into(),
                None,
            )
        })
        .collect();
    Symbol::new(row, Some(None), false, params)
}

/// A side holding the one symbol, which is public.
fn side(symbol: Symbol) -> Side {
    let public: HashSet<String> = [symbol.qualified().to_string()].into_iter().collect();
    Side::new(vec![symbol], public, HashMap::new())
}

/// The names of the parameters the rule reports for the old and the new function.
fn reported(old: Symbol, new: Symbol) -> Vec<Option<String>> {
    let change = Change::of(side(old), side(new));
    ParameterVariadicAdded::hits(&change)
        .into_iter()
        .map(|hit| {
            let finding = hit.into_finding(&ParameterVariadicAdded::SPEC);
            assert!(finding.facts.missing().is_empty());
            finding.facts.parameter
        })
        .collect()
}

#[test]
fn a_variadic_parameter_added_alone_is_reported_by_name() {
    assert_eq!(
        reported(function(1, false), function(2, true)),
        [Some("p1".to_string())]
    );
}

#[test]
fn a_variadic_parameter_added_with_another_one_is_left_to_the_required_rule() {
    assert!(reported(function(1, false), function(3, true)).is_empty());
}

#[test]
fn a_positional_parameter_added_is_not_reported() {
    assert!(reported(function(1, false), function(2, false)).is_empty());
}
