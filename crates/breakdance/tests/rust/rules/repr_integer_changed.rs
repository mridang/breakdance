//! Rule tests for `repr_integer_changed`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use breakdance::ir::rule::Severity;
use serde_json::json;

fn with_repr(repr: serde_json::Value) -> breakdance::model::Snapshot {
    let mut snapshot = sample();
    symbol_mut(&mut snapshot, "sample_api::Repr")
        .ext
        .insert("repr".into(), repr);
    snapshot
}

#[test]
fn an_enum_whose_repr_integer_changes_is_breaking() {
    let (old, new) = (with_repr(json!(["u8"])), with_repr(json!(["u16"])));
    let found = run("REPR_INTEGER_CHANGED", &old, &new);
    assert_one(
        &found,
        "REPR_INTEGER_CHANGED",
        "sample_api::Repr",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "type.changed"),
            ("kind", "enum"),
            ("name", "Repr"),
            ("before", "u8"),
            ("after", "u16"),
        ],
    );
}

#[test]
fn an_enum_that_loses_its_repr_integer_is_breaking() {
    let (old, new) = (with_repr(json!(["u8"])), with_repr(json!([])));
    let found = run("REPR_INTEGER_CHANGED", &old, &new);
    assert_one(
        &found,
        "REPR_INTEGER_CHANGED",
        "sample_api::Repr",
        Severity::Breaking,
    );
}

#[test]
fn an_enum_whose_repr_integer_is_unchanged_is_not_reported() {
    let (old, new) = (with_repr(json!(["u8"])), with_repr(json!(["C", "u8"])));
    assert!(run("REPR_INTEGER_CHANGED", &old, &new).is_empty());
}

#[test]
fn an_enum_that_gains_a_repr_integer_is_not_reported() {
    let (old, new) = (with_repr(json!([])), with_repr(json!(["u8"])));
    assert!(run("REPR_INTEGER_CHANGED", &old, &new).is_empty());
}
