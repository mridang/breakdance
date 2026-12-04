//! Rule tests for `type_marked_deprecated`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use super_ast::ir::rule::Severity;

#[test]
fn a_newly_deprecated_type_is_reported_for_review() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::shapes::Point").deprecated = deprecated();
    let found = run("TYPE_MARKED_DEPRECATED", &old, &new);
    assert_one(
        &found,
        "TYPE_MARKED_DEPRECATED",
        "sample_api::shapes::Point",
        Severity::Review,
    );
}
