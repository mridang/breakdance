//! Rule tests for `function_unsafe_added`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_function_becoming_unsafe_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::leaks")
        .modifiers
        .push("unsafe".into());
    let found = run("FUNCTION_UNSAFE_ADDED", &old, &new);
    assert_one(
        &found,
        "FUNCTION_UNSAFE_ADDED",
        "sample_api::leaks",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "modifier.added"),
            ("kind", "function"),
            ("name", "leaks"),
            ("modifier", "unsafe"),
        ],
    );
}

#[test]
fn a_non_public_function_changing_gives_no_findings() {
    let old = sample();
    let mut new = old.clone();
    let leaks = symbol_mut(&mut new, "sample_api::leaks");
    leaks.visibility = breakdance::model::Visibility::Private;
    leaks.modifiers.push("unsafe".into());
    assert!(run("FUNCTION_UNSAFE_ADDED", &old, &new).is_empty());
}
