//! Rule tests for `inherent_method_receiver_changed`: each case runs the rule on two snapshots and checks its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;
use serde_json::json;

#[test]
fn an_inherent_method_taking_a_mut_ref_receiver_instead_of_a_ref_is_breaking() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::shapes::Point::raw")
        .ext
        .insert(
            "self_receiver".into(),
            json!({ "kind": "ref", "text": "&self" }),
        );
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::shapes::Point::raw")
        .ext
        .insert(
            "self_receiver".into(),
            json!({ "kind": "ref_mut", "text": "&mut self" }),
        );
    let found = run("INHERENT_METHOD_RECEIVER_CHANGED", &old, &new);
    assert_one(
        &found,
        "INHERENT_METHOD_RECEIVER_CHANGED",
        "sample_api::shapes::Point::raw",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "parameter.passing-changed"),
            ("kind", "method"),
            ("name", "raw"),
            ("owner", "sample_api::shapes::Point"),
            ("parameter", "self"),
            ("before", "&self"),
            ("after", "&mut self"),
        ],
    );
}

#[test]
fn an_inherent_method_retyping_its_receiver_is_breaking() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::shapes::Point::raw")
        .ext
        .insert(
            "self_receiver".into(),
            json!({ "kind": "typed", "text": "self: Box<Self>" }),
        );
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::shapes::Point::raw")
        .ext
        .insert(
            "self_receiver".into(),
            json!({ "kind": "typed", "text": "self: Rc<Self>" }),
        );
    let found = run("INHERENT_METHOD_RECEIVER_CHANGED", &old, &new);
    assert_one(
        &found,
        "INHERENT_METHOD_RECEIVER_CHANGED",
        "sample_api::shapes::Point::raw",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "parameter.type-changed"),
            ("parameter", "self"),
            ("before", "self: Box<Self>"),
            ("after", "self: Rc<Self>"),
        ],
    );
}
