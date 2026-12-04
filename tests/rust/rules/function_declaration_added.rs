//! Rule tests for `function_added`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use super_ast::ir::rule::Severity;

#[test]
fn a_new_free_function_is_reported_for_review() {
    let old = sample();
    let mut new = old.clone();
    add_like(
        &mut new,
        "sample_api::generic",
        "sample_api::added_fn",
        "sample_api",
    );
    let found = run("FUNCTION_DECLARATION_ADDED", &old, &new);
    assert_one(
        &found,
        "FUNCTION_DECLARATION_ADDED",
        "sample_api::added_fn",
        Severity::Review,
    );
}
