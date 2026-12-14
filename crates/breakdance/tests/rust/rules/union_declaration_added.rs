//! Rule tests for `union_added`: each case runs the rule on two snapshots and checks its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_new_union_is_reported_for_review() {
    let old = sample();
    let mut new = old.clone();
    add_like(&mut new, "sample_api::U", "sample_api::V", "sample_api");
    let found = run("UNION_DECLARATION_ADDED", &old, &new);
    assert_one(
        &found,
        "UNION_DECLARATION_ADDED",
        "sample_api::V",
        Severity::Review,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "declaration.added"),
            ("kind", "union"),
            ("name", "V"),
        ],
    );
}
