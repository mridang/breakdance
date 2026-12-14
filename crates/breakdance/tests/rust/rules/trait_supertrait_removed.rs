//! Rule tests for `supertrait_removed`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_supertrait_removed_from_a_trait_is_breaking() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::Shape")
        .supertypes
        .push(extends("Clone"));
    let new = sample();
    let found = run("TRAIT_SUPERTRAIT_REMOVED", &old, &new);
    assert_one(
        &found,
        "TRAIT_SUPERTRAIT_REMOVED",
        "sample_api::Shape",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "parent.removed"),
            ("kind", "trait"),
            ("name", "Shape"),
            ("before", "Clone"),
        ],
    );
}
