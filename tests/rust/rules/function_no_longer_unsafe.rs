//! Rule tests for `function_no_longer_unsafe`: each case runs the rule on two snapshots and checks
//! its findings.

use crate::common::*;
use super_ast::ir::rule::Severity;

#[test]
fn a_function_losing_unsafe_is_reported_for_review() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::shapes::Point::raw")
        .modifiers
        .retain(|m| m != "unsafe");
    let found = run("FUNCTION_NO_LONGER_UNSAFE", &old, &new);
    assert_one(
        &found,
        "FUNCTION_NO_LONGER_UNSAFE",
        "sample_api::shapes::Point::raw",
        Severity::Review,
    );
}
