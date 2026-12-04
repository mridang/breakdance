//! Rule tests for `derive_trait_impl_removed`: each case runs the rule on two snapshots and checks
//! its findings.

use crate::common::*;
use super_ast::ir::rule::Severity;

#[test]
fn a_struct_losing_a_derived_trait_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::shapes::Point")
        .supertypes
        .retain(|s| s.ty.text != "Clone");
    let found = run("DERIVE_TRAIT_IMPL_REMOVED", &old, &new);
    assert_one(
        &found,
        "DERIVE_TRAIT_IMPL_REMOVED",
        "sample_api::shapes::Point",
        Severity::Breaking,
    );
}
