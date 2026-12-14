//! Rule tests for `struct_kind_changed`: each case runs the rule on two snapshots and checks its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;
use serde_json::json;

#[test]
fn a_unit_struct_becoming_a_plain_struct_is_breaking() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::shapes::Point")
        .ext
        .insert("struct_kind".into(), json!("unit"));
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::shapes::Point")
        .ext
        .insert("struct_kind".into(), json!("plain"));
    let found = run("STRUCT_KIND_CHANGED", &old, &new);
    assert_one(
        &found,
        "STRUCT_KIND_CHANGED",
        "sample_api::shapes::Point",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "declaration.kind-changed"),
            ("kind", "struct"),
            ("name", "Point"),
            ("before", "unit"),
            ("after", "plain"),
        ],
    );
}
