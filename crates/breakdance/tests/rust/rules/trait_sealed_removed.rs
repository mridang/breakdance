//! Rule tests for `unconditionally_sealed_trait_became_unsealed`: each case runs the rule on two
//! snapshots and checks its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_trait_losing_a_crate_supertrait_is_reported_for_review() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::Shape")
        .supertypes
        .push(extends("crate_x::Sealed"));
    let new = sample();
    let found = run("TRAIT_SEALED_REMOVED", &old, &new);
    assert_one(
        &found,
        "TRAIT_SEALED_REMOVED",
        "sample_api::Shape",
        Severity::Review,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "modifier.removed"),
            ("kind", "trait"),
            ("name", "Shape"),
            ("modifier", "sealed"),
        ],
    );
}
