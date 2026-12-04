//! Unit tests for `change`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;

fn function(returns: Option<&str>) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "pkg.Count".into(),
        name: "Count".into(),
        kind: None,
        source_kind: "function".into(),
        visibility: Some("public".into()),
        internal: false,
        parent_id: None,
        parent_name: None,
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    Symbol::new(row, Some(returns.map(String::from)), false, Vec::new())
}

fn method(modifiers: &[&str], params: &[(&str, &str)], type_params: &[(&str, &[&str])]) -> Symbol {
    let row = SymbolRow {
        id: 2,
        qualified: "pkg.Client#Send()".into(),
        name: "Send".into(),
        kind: Some("Method".into()),
        source_kind: "method".into(),
        visibility: Some("public".into()),
        internal: false,
        parent_id: None,
        parent_name: None,
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    let params = params
        .iter()
        .zip(0..)
        .map(|((name, ty), i)| Param::new(i, name.to_string(), Some(ty.to_string())))
        .collect();
    let type_params = type_params
        .iter()
        .map(|(name, bounds)| {
            TypeParam::new(
                name.to_string(),
                bounds.iter().map(|b| b.to_string()).collect(),
            )
        })
        .collect();
    let shape = Shape::new(
        modifiers.iter().map(|m| m.to_string()).collect(),
        Default::default(),
        type_params,
        Default::default(),
    );
    Symbol::new(row, Some(None), false, params).with_shape(shape)
}

#[test]
fn a_modifier_is_gained_only_when_the_old_symbol_lacked_it() {
    let (plain, sealed) = (method(&[], &[], &[]), method(&["sealed"], &[], &[]));
    let gained = SymbolPair {
        old: &plain,
        new: &sealed,
    };
    let lost = SymbolPair {
        old: &sealed,
        new: &plain,
    };
    assert!(gained.gained_modifier("sealed"));
    assert!(!lost.gained_modifier("sealed"));
    assert!(lost.toggled_modifier("sealed"));
    assert!(!gained.toggled_modifier("static"));
}

#[test]
fn added_bounds_match_type_parameters_by_position_and_name() {
    let old = method(&[], &[], &[("T", &[])]);
    let bounded = method(&[], &[], &[("T", &["IComparable"])]);
    let renamed = method(&[], &[], &[("U", &["IComparable"])]);
    let more = method(&[], &[], &[("T", &["IComparable"]), ("U", &[])]);
    let bounds = |new: &Symbol| SymbolPair { old: &old, new }.added_bounds().len();
    assert_eq!(bounds(&bounded), 1);
    assert_eq!(bounds(&renamed), 0);
    assert_eq!(bounds(&more), 0);
    let pair = SymbolPair {
        old: &old,
        new: &renamed,
    };
    assert!(pair.type_param_names_changed());
}

#[test]
fn parameters_are_matched_by_name_from_either_side() {
    let old = method(&[], &[("to", "string"), ("cc", "string")], &[]);
    let new = method(&[], &[("body", "string"), ("to", "Address")], &[]);
    let pair = SymbolPair {
        old: &old,
        new: &new,
    };
    let from_old: Vec<_> = pair
        .params_from_old()
        .into_iter()
        .map(|(b, a)| (b.name(), a.map(Param::position)))
        .collect();
    assert_eq!(from_old, [("to", Some(1)), ("cc", None)]);
    let from_new: Vec<_> = pair
        .params_from_new()
        .into_iter()
        .map(|(b, a)| (b.map(Param::position), a.name()))
        .collect();
    assert_eq!(from_new, [(None, "body"), (Some(0), "to")]);
}

#[test]
fn return_types_differ_only_when_both_symbols_have_signatures() {
    let (int, long) = (function(Some("int")), function(Some("long")));
    let none = method(&[], &[], &[]);
    let changed = SymbolPair {
        old: &int,
        new: &long,
    };
    assert!(changed.returns_differ());
    let unchanged = SymbolPair {
        old: &int,
        new: &int,
    };
    assert!(!unchanged.returns_differ());
    let dropped = SymbolPair {
        old: &int,
        new: &none,
    };
    assert!(dropped.returns_differ());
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
