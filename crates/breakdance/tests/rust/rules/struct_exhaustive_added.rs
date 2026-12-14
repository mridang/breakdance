//! Rule tests for `exhaustive_struct_added`: each case runs the rule on two snapshots and checks
//! its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_new_exhaustive_struct_is_reported_for_review() {
    let old = sample();
    let mut new = old.clone();
    add_like(
        &mut new,
        "sample_api::shapes::Point",
        "sample_api::shapes::Extra",
        "sample_api::shapes",
    );
    let found = run("STRUCT_EXHAUSTIVE_ADDED", &old, &new);
    assert_one(
        &found,
        "STRUCT_EXHAUSTIVE_ADDED",
        "sample_api::shapes::Extra",
        Severity::Review,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "declaration.added"),
            ("kind", "struct"),
            ("name", "Extra"),
        ],
    );
}
