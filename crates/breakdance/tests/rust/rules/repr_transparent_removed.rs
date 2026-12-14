//! Rule tests for `repr_transparent_removed`: each case runs the rule on two snapshots and checks its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;
use serde_json::json;

#[test]
fn a_struct_losing_repr_transparent_is_breaking() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::shapes::Point")
        .ext
        .insert("repr".into(), json!(["transparent"]));
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::shapes::Point")
        .ext
        .insert("repr".into(), json!([]));
    let found = run("REPR_TRANSPARENT_REMOVED", &old, &new);
    assert_one(
        &found,
        "REPR_TRANSPARENT_REMOVED",
        "sample_api::shapes::Point",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "modifier.removed"),
            ("kind", "struct"),
            ("name", "Point"),
            ("modifier", "transparent"),
        ],
    );
}
