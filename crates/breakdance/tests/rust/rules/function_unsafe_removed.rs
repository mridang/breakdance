//! Rule tests for `function_no_longer_unsafe`: each case runs the rule on two snapshots and checks
//! its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_function_losing_unsafe_is_reported_for_review() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::shapes::Point::raw")
        .modifiers
        .retain(|m| m != "unsafe");
    let found = run("FUNCTION_UNSAFE_REMOVED", &old, &new);
    assert_one(
        &found,
        "FUNCTION_UNSAFE_REMOVED",
        "sample_api::shapes::Point::raw",
        Severity::Review,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "modifier.removed"),
            ("kind", "method"),
            ("name", "raw"),
            ("owner", "sample_api::shapes::Point"),
            ("modifier", "unsafe"),
        ],
    );
}
