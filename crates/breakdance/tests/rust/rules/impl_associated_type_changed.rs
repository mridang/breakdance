//! Rule tests for `impl_associated_type_changed`: each case runs the rule on two snapshots and checks its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;
use serde_json::json;

#[test]
fn a_type_whose_associated_type_in_an_impl_changes_is_breaking() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::shapes::Point")
        .ext
        .insert(
            "trait_impls".into(),
            json!([{ "trait": "Iterator", "assoc_types": { "Item": "u8" } }]),
        );
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::shapes::Point")
        .ext
        .insert(
            "trait_impls".into(),
            json!([{ "trait": "Iterator", "assoc_types": { "Item": "u16" } }]),
        );
    let found = run("IMPL_ASSOCIATED_TYPE_CHANGED", &old, &new);
    assert_one(
        &found,
        "IMPL_ASSOCIATED_TYPE_CHANGED",
        "sample_api::shapes::Point",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "type.changed"),
            ("kind", "associated type"),
            ("name", "Iterator::Item"),
            ("owner", "sample_api::shapes::Point"),
            ("before", "u8"),
            ("after", "u16"),
        ],
    );
}
