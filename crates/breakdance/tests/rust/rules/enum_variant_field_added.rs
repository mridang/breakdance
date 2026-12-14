//! Rule tests for `enum_variant_field_added`: each case runs the rule on two snapshots and checks
//! its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_field_added_to_an_exhaustive_variant_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    add_like(
        &mut new,
        "sample_api::shapes::Kind::B.0",
        "sample_api::shapes::Kind::B.1",
        "sample_api::shapes::Kind::B",
    );
    symbol_mut(&mut new, "sample_api::shapes::Kind::B.1").name = "1".into();
    let found = run("ENUM_VARIANT_FIELD_ADDED", &old, &new);
    assert_one(
        &found,
        "ENUM_VARIANT_FIELD_ADDED",
        "sample_api::shapes::Kind::B",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "member.added"),
            ("kind", "field"),
            ("name", "1"),
            ("owner", "sample_api::shapes::Kind::B"),
        ],
    );
}

#[test]
fn a_field_added_to_a_non_exhaustive_variant_is_not_reported() {
    let old = sample();
    let mut new = old.clone();
    add_like(
        &mut new,
        "sample_api::shapes::Kind::B.0",
        "sample_api::shapes::Kind::B.1",
        "sample_api::shapes::Kind::B",
    );
    symbol_mut(&mut new, "sample_api::shapes::Kind::B")
        .modifiers
        .push("non_exhaustive".into());
    assert!(run("ENUM_VARIANT_FIELD_ADDED", &old, &new).is_empty());
}
