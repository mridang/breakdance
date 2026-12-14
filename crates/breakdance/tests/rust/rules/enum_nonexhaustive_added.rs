//! Rule tests for `enum_marked_non_exhaustive`: each case runs the rule on two snapshots and checks
//! its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn marking_an_enum_non_exhaustive_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::Repr")
        .modifiers
        .push("non_exhaustive".into());
    let found = run("ENUM_NONEXHAUSTIVE_ADDED", &old, &new);
    assert_one(
        &found,
        "ENUM_NONEXHAUSTIVE_ADDED",
        "sample_api::Repr",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "modifier.added"),
            ("kind", "enum"),
            ("name", "Repr"),
            ("modifier", "non-exhaustive"),
        ],
    );
}
