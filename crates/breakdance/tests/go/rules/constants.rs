//! Constant, parameter-type and result-type rules: changed values, changed parameter types and
//! results.

use super::*;

#[test]
fn a_constant_whose_value_changes_is_flagged() {
    let constant = |value: &str| {
        let mut s = make_symbol("example.com/lib.C", Kind::Constant, Some("example.com/lib"));
        s.value = Some(value.into());
        s
    };
    let old = make_snapshot(vec![constant("1")]);
    let new = make_snapshot(vec![constant("-1")]);
    let findings = run("CONSTANT_VALUE_CHANGED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public example.com/lib.C changed value: 1 -> -1"
    );
}

#[test]
fn a_parameter_whose_type_changes_is_flagged_by_position() {
    let old = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[("a", "int")],
        None,
    )]);
    let new = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[("b", "string")],
        None,
    )]);
    let findings = run("PARAMETER_TYPE_CHANGED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public example.com/lib.F changed parameter a: int -> string"
    );
}

#[test]
fn a_changed_removed_or_gained_result_type_is_flagged() {
    let old = make_snapshot(vec![make_function("example.com/lib.F", &[], Some("int"))]);
    let changed = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[],
        Some("string"),
    )]);
    let removed = make_snapshot(vec![make_function("example.com/lib.F", &[], None)]);
    assert_eq!(
        run("RETURN_TYPE_CHANGED", &old, &changed)[0].message,
        "public example.com/lib.F changed result type: int -> string"
    );
    assert_eq!(
        run("RETURN_TYPE_CHANGED", &old, &removed)[0].message,
        "public example.com/lib.F changed result type: int -> (none)"
    );
    assert_eq!(
        run("RETURN_TYPE_CHANGED", &removed, &old)[0].message,
        "public example.com/lib.F changed result type: (none) -> int"
    );
}
