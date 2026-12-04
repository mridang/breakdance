//! Rule tests for `return_changed_type`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use super_ast::ir::rule::Severity;

#[test]
fn a_return_type_changing_is_breaking() {
    let mut old = sample();
    signature(&mut old, "sample_api::leaks", &[], Some("u8"));
    let mut new = old.clone();
    signature(&mut new, "sample_api::leaks", &[], Some("u16"));
    let found = run("RETURN_CHANGED_TYPE", &old, &new);
    assert_one(
        &found,
        "RETURN_CHANGED_TYPE",
        "sample_api::leaks",
        Severity::Breaking,
    );
}
