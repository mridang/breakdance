//! Rule tests for `parameter_removed`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_parameter_removed_from_a_function_is_breaking() {
    let mut old = sample();
    signature(
        &mut old,
        "sample_api::leaks",
        &[("a", "u8"), ("b", "u8")],
        None,
    );
    let mut new = old.clone();
    signature(&mut new, "sample_api::leaks", &[("a", "u8")], None);
    let found = run("PARAMETER_DECLARATION_REMOVED", &old, &new);
    assert_one(
        &found,
        "PARAMETER_DECLARATION_REMOVED",
        "sample_api::leaks",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "parameter.removed"),
            ("kind", "function"),
            ("name", "leaks"),
            ("parameter", "b"),
        ],
    );
}
