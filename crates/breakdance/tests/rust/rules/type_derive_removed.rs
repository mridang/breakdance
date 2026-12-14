//! Rule tests for `derive_trait_impl_removed`: each case runs the rule on two snapshots and checks
//! its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_struct_losing_a_derived_trait_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::shapes::Point")
        .supertypes
        .retain(|s| s.ty.text != "Clone");
    let found = run("TYPE_DERIVE_REMOVED", &old, &new);
    assert_one(
        &found,
        "TYPE_DERIVE_REMOVED",
        "sample_api::shapes::Point",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "parent.removed"),
            ("kind", "struct"),
            ("name", "Point"),
            ("before", "Clone"),
        ],
    );
}
