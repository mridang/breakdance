//! Rule tests for `enum_marked_non_exhaustive`: each case runs the rule on two snapshots and checks
//! its findings.

use crate::common::*;
use super_ast::ir::rule::Severity;

#[test]
fn marking_an_enum_non_exhaustive_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::Repr")
        .modifiers
        .push("non_exhaustive".into());
    let found = run("ENUM_MARKED_NON_EXHAUSTIVE", &old, &new);
    assert_one(
        &found,
        "ENUM_MARKED_NON_EXHAUSTIVE",
        "sample_api::Repr",
        Severity::Breaking,
    );
}
