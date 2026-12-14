//! Rule tests for `trait_method_added`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_required_method_added_to_a_trait_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    add_like(
        &mut new,
        "sample_api::Shape::area",
        "sample_api::Shape::extra",
        "sample_api::Shape",
    );
    let found = run("TRAIT_METHOD_ADDED", &old, &new);
    assert_one(
        &found,
        "TRAIT_METHOD_ADDED",
        "sample_api::Shape",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "member.requirement-added"),
            ("kind", "method"),
            ("name", "extra"),
            ("owner", "sample_api::Shape"),
        ],
    );
    assert_eq!(
        found[0].message,
        "sample_api::Shape now requires the method extra. Every implementation must add it."
    );
}

#[test]
fn a_defaulted_method_added_to_a_trait_is_not_breaking() {
    let old = sample();
    let mut new = old.clone();
    add_like(
        &mut new,
        "sample_api::Shape::name",
        "sample_api::Shape::extra",
        "sample_api::Shape",
    );
    symbol_mut(&mut new, "sample_api::Shape::extra")
        .modifiers
        .push("default".into());
    assert!(run("TRAIT_METHOD_ADDED", &old, &new).is_empty());
}
