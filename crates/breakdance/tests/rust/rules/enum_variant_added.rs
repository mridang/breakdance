//! Rule tests for `enum_variant_added`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_variant_added_to_an_exhaustive_enum_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    add_like(
        &mut new,
        "sample_api::Repr::X",
        "sample_api::Repr::Z",
        "sample_api::Repr",
    );
    let found = run("ENUM_VARIANT_ADDED", &old, &new);
    assert_one(
        &found,
        "ENUM_VARIANT_ADDED",
        "sample_api::Repr",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "member.added"),
            ("kind", "enum_case"),
            ("name", "Z"),
            ("owner", "sample_api::Repr"),
        ],
    );
    assert_eq!(
        found[0].message,
        "sample_api::Repr has a new enum_case Z. Code that matches or builds every member fails."
    );
}

#[test]
fn a_variant_added_to_a_non_exhaustive_enum_is_not_breaking() {
    let old = sample();
    let mut new = old.clone();
    add_like(
        &mut new,
        "sample_api::shapes::Kind::A",
        "sample_api::shapes::Kind::Z",
        "sample_api::shapes::Kind",
    );
    assert!(run("ENUM_VARIANT_ADDED", &old, &new).is_empty());
}

#[test]
fn a_variant_added_where_the_old_enum_omitted_variants_is_not_reported() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::Repr")
        .ext
        .insert("has_stripped_variants".into(), serde_json::json!(true));
    let mut new = old.clone();
    add_like(
        &mut new,
        "sample_api::Repr::X",
        "sample_api::Repr::Z",
        "sample_api::Repr",
    );
    assert!(run("ENUM_VARIANT_ADDED", &old, &new).is_empty());
}
