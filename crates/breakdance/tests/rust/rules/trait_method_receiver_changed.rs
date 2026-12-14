//! Rule tests for `trait_method_receiver_changed`: each case runs the rule on two snapshots and checks its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;
use serde_json::json;

#[test]
fn a_trait_method_taking_a_mut_ref_receiver_instead_of_a_ref_is_breaking() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::Shape::area").ext.insert(
        "self_receiver".into(),
        json!({ "kind": "ref", "text": "&self" }),
    );
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::Shape::area").ext.insert(
        "self_receiver".into(),
        json!({ "kind": "ref_mut", "text": "&mut self" }),
    );
    let found = run("TRAIT_METHOD_RECEIVER_CHANGED", &old, &new);
    assert_one(
        &found,
        "TRAIT_METHOD_RECEIVER_CHANGED",
        "sample_api::Shape::area",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "parameter.passing-changed"),
            ("kind", "method"),
            ("name", "area"),
            ("owner", "sample_api::Shape"),
            ("parameter", "self"),
            ("before", "&self"),
            ("after", "&mut self"),
        ],
    );
}
