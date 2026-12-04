//! Rule tests for `unconditionally_sealed_trait_became_unsealed`: each case runs the rule on two
//! snapshots and checks its findings.

use crate::common::*;
use super_ast::ir::rule::Severity;

#[test]
fn a_trait_losing_a_crate_supertrait_is_reported_for_review() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::Shape")
        .supertypes
        .push(extends("crate_x::Sealed"));
    let new = sample();
    let found = run("UNCONDITIONALLY_SEALED_TRAIT_BECAME_UNSEALED", &old, &new);
    assert_one(
        &found,
        "UNCONDITIONALLY_SEALED_TRAIT_BECAME_UNSEALED",
        "sample_api::Shape",
        Severity::Review,
    );
}
