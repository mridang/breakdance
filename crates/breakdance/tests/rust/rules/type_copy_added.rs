//! Rule tests for `copy_impl_added`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_struct_gaining_copy_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::shapes::Point")
        .supertypes
        .push(implements("Copy"));
    let found = run("TYPE_COPY_ADDED", &old, &new);
    assert_one(
        &found,
        "TYPE_COPY_ADDED",
        "sample_api::shapes::Point",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "parent.added"),
            ("kind", "struct"),
            ("name", "Point"),
            ("after", "Copy"),
        ],
    );
}
