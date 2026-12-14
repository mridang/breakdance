//! Rule tests for `trait_associated_type_added`: each case runs the rule on two snapshots and checks its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_trait_gaining_an_associated_type_without_a_default_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    add_like(
        &mut new,
        "sample_api::Alias",
        "sample_api::Shape::Item",
        "sample_api::Shape",
    );
    symbol_mut(&mut new, "sample_api::Shape::Item").ty = None;
    let found = run("TRAIT_ASSOCIATED_TYPE_ADDED", &old, &new);
    assert_one(
        &found,
        "TRAIT_ASSOCIATED_TYPE_ADDED",
        "sample_api::Shape",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "member.requirement-added"),
            ("kind", "type_alias"),
            ("name", "Item"),
            ("owner", "sample_api::Shape"),
        ],
    );
}
