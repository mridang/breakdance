//! Rule tests for `struct_field_added`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

/// The sample's `Point` with every field public: its private field is taken out of the page.
fn all_public_point() -> breakdance::model::Snapshot {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::shapes::Point")
        .ext
        .remove("has_stripped_fields");
    old
}

#[test]
fn a_public_field_added_to_a_plain_struct_is_breaking() {
    let old = all_public_point();
    let mut new = old.clone();
    add_like(
        &mut new,
        "sample_api::shapes::Point.x",
        "sample_api::shapes::Point.extra",
        "sample_api::shapes::Point",
    );
    symbol_mut(&mut new, "sample_api::shapes::Point.extra").name = "extra".into();
    let found = run("STRUCT_FIELD_ADDED", &old, &new);
    assert_one(
        &found,
        "STRUCT_FIELD_ADDED",
        "sample_api::shapes::Point",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "member.added"),
            ("kind", "field"),
            ("name", "extra"),
            ("owner", "sample_api::shapes::Point"),
        ],
    );
}

#[test]
fn a_field_added_to_a_non_exhaustive_struct_is_not_breaking() {
    let mut old = all_public_point();
    symbol_mut(&mut old, "sample_api::shapes::Point")
        .modifiers
        .push("non_exhaustive".into());
    let mut new = old.clone();
    add_like(
        &mut new,
        "sample_api::shapes::Point.x",
        "sample_api::shapes::Point.extra",
        "sample_api::shapes::Point",
    );
    assert!(run("STRUCT_FIELD_ADDED", &old, &new).is_empty());
}
