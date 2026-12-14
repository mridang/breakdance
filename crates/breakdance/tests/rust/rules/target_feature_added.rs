//! Rule tests for `target_feature_added`: each case runs the rule on two snapshots and checks its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;
use serde_json::json;

#[test]
fn a_function_requiring_a_new_target_feature_is_breaking() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::leaks")
        .ext
        .insert("target_features".into(), json!([]));
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::leaks")
        .ext
        .insert("target_features".into(), json!(["avx2"]));
    let found = run("TARGET_FEATURE_ADDED", &old, &new);
    assert_one(
        &found,
        "TARGET_FEATURE_ADDED",
        "sample_api::leaks",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "modifier.added"),
            ("kind", "function"),
            ("name", "leaks"),
            ("modifier", "target-feature"),
        ],
    );
}
