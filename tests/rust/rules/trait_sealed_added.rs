//! Rule tests for `trait_newly_sealed`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use super_ast::ir::rule::Severity;

#[test]
fn a_trait_gaining_a_sealing_supertrait_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::Shape")
        .supertypes
        .push(extends("crate_x::Sealed"));
    let found = run("TRAIT_SEALED_ADDED", &old, &new);
    assert_one(
        &found,
        "TRAIT_SEALED_ADDED",
        "sample_api::Shape",
        Severity::Breaking,
    );
}
