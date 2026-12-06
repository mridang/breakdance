//! Unit tests for `param`, kept beside the code they check.

use super::*;

/// A parameter at a position, with the kind the IR stores for it. A kind the page does not settle
/// is stored as `block`.
fn param(position: i64, name: &str, kind: &str) -> Param {
    Param::new(position, name.into(), None).with_passing(false, kind.into(), None)
}

#[test]
fn an_unknown_kind_is_not_compared_with_a_variadic_one() {
    let old = [param(0, "x", "block")];
    let new = [param(0, "x", "variadic")];
    assert!(ParamChange::new(&old, &new).kind_changed().is_empty());
}

#[test]
fn an_unknown_kind_that_becomes_keyword_only_is_reported_as_breaking_either_way() {
    let old = [param(0, "x", "block")];
    let new = [param(0, "x", "keyword_only")];
    assert_eq!(
        ParamChange::new(&old, &new).kind_changed(),
        vec!["x: unknown -> keyword_only".to_string()]
    );
}

#[test]
fn an_unknown_kind_that_becomes_keyword_variadic_is_reported_unless_var_positional_absorbs_it() {
    let old = [param(0, "x", "block")];
    let new = [param(0, "x", "keyword_variadic")];
    assert_eq!(
        ParamChange::new(&old, &new).kind_changed(),
        vec!["x: unknown -> keyword_variadic".to_string()]
    );
    let absorbed = [
        param(0, "x", "keyword_variadic"),
        param(1, "args", "variadic"),
    ];
    assert!(ParamChange::new(&old, &absorbed).kind_changed().is_empty());
}

#[test]
fn a_kind_that_becomes_unknown_is_not_compared() {
    let old = [param(0, "x", "keyword_only")];
    let new = [param(0, "x", "block")];
    assert!(ParamChange::new(&old, &new).kind_changed().is_empty());
    let old = [param(0, "x", "positional")];
    assert!(ParamChange::new(&old, &new).kind_changed().is_empty());
}

#[test]
fn a_known_positional_parameter_that_becomes_variadic_is_still_compared() {
    let old = [param(0, "x", "positional")];
    let new = [param(0, "x", "variadic")];
    assert_eq!(
        ParamChange::new(&old, &new).kind_changed(),
        vec!["x: positional -> variadic".to_string()]
    );
}

#[test]
fn an_unknown_parameter_absorbed_by_var_positional_is_not_removed() {
    let old = [param(0, "x", "block")];
    let new = [param(0, "args", "variadic")];
    assert!(ParamChange::new(&old, &new).removed().is_empty());
}

#[test]
fn an_unknown_parameter_that_moves_position_is_still_reported() {
    let old = [param(0, "a", "block"), param(1, "b", "block")];
    let new = [param(0, "b", "block"), param(1, "a", "block")];
    assert_eq!(
        ParamChange::new(&old, &new).moved(),
        vec![
            "a: position 0 -> 1".to_string(),
            "b: position 1 -> 0".to_string()
        ]
    );
}

#[test]
fn a_positional_only_parameter_that_becomes_variadic_keeps_calls_working() {
    let old = [param(0, "x", "positional_only")];
    let new = [param(0, "x", "variadic")];
    assert!(ParamChange::new(&old, &new).passing_safe_at(0));
}

#[test]
fn a_keyword_only_parameter_that_becomes_variadic_is_safe_only_beside_var_keyword() {
    let old = [param(0, "x", "keyword_only")];
    let alone = [param(0, "x", "variadic")];
    assert!(!ParamChange::new(&old, &alone).passing_safe_at(0));
    let beside = [param(0, "x", "variadic"), param(1, "y", "keyword_variadic")];
    assert!(ParamChange::new(&old, &beside).passing_safe_at(0));
}

#[test]
fn a_parameter_with_no_new_counterpart_by_name_is_not_judged_by_passing() {
    let old = [param(0, "x", "positional")];
    let new = [param(0, "y", "keyword_only")];
    assert!(ParamChange::new(&old, &new).passing_safe_at(0));
}
