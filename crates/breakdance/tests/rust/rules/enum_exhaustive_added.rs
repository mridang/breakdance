//! Rule tests for `exhaustive_enum_added`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_new_exhaustive_enum_is_reported_for_review() {
    let old = sample();
    let mut new = old.clone();
    add_like(
        &mut new,
        "sample_api::Repr",
        "sample_api::Fresh",
        "sample_api",
    );
    let found = run("ENUM_EXHAUSTIVE_ADDED", &old, &new);
    assert_one(
        &found,
        "ENUM_EXHAUSTIVE_ADDED",
        "sample_api::Fresh",
        Severity::Review,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "declaration.added"),
            ("kind", "enum"),
            ("name", "Fresh"),
        ],
    );
}
