//! Rule tests for `trait_added_supertrait`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_trait_gaining_a_supertrait_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::Shape")
        .supertypes
        .push(extends("Clone"));
    let found = run("TRAIT_SUPERTRAIT_ADDED", &old, &new);
    assert_one(
        &found,
        "TRAIT_SUPERTRAIT_ADDED",
        "sample_api::Shape",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "parent.added"),
            ("kind", "trait"),
            ("name", "Shape"),
            ("after", "Clone"),
        ],
    );
    assert_eq!(
        found[0].message,
        "The trait Shape now includes Clone. Review code that extends or implements it."
    );
}
