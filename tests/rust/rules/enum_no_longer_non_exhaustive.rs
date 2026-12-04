//! Rule tests for `enum_no_longer_non_exhaustive`: each case runs the rule on two snapshots and
//! checks its findings.

use crate::common::*;
use super_ast::ir::rule::Severity;

#[test]
fn dropping_non_exhaustive_from_an_enum_is_reported_for_review() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::shapes::Kind")
        .modifiers
        .retain(|m| m != "non_exhaustive");
    let found = run("ENUM_NO_LONGER_NON_EXHAUSTIVE", &old, &new);
    assert_one(
        &found,
        "ENUM_NO_LONGER_NON_EXHAUSTIVE",
        "sample_api::shapes::Kind",
        Severity::Review,
    );
}
