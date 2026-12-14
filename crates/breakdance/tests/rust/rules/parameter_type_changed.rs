//! Rule tests for `parameter_changed_type`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_parameter_changing_its_type_is_breaking() {
    let mut old = sample();
    signature(&mut old, "sample_api::leaks", &[("a", "u8")], None);
    let mut new = old.clone();
    signature(&mut new, "sample_api::leaks", &[("a", "u16")], None);
    let found = run("PARAMETER_TYPE_CHANGED", &old, &new);
    assert_one(
        &found,
        "PARAMETER_TYPE_CHANGED",
        "sample_api::leaks",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "parameter.type-changed"),
            ("kind", "function"),
            ("name", "leaks"),
            ("parameter", "a"),
            ("before", "u8"),
            ("after", "u16"),
        ],
    );
}
