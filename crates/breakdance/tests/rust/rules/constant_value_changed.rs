//! Rule tests for `constant_value_changed`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_constant_changing_its_value_is_reported_for_review() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::MAX").value = Some("1".into());
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::MAX").value = Some("2".into());
    let found = run("CONSTANT_VALUE_CHANGED", &old, &new);
    assert_one(
        &found,
        "CONSTANT_VALUE_CHANGED",
        "sample_api::MAX",
        Severity::Review,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "value.changed"),
            ("kind", "constant"),
            ("name", "MAX"),
            ("before", "1"),
            ("after", "2"),
        ],
    );
}
