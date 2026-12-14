//! Rule tests for `function_must_use_added`: each case runs the rule on two snapshots and checks
//! its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_public_function_gaining_must_use_is_reported_for_review() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::leaks")
        .modifiers
        .push("must_use".into());
    let found = run("FUNCTION_MUST_USE_ADDED", &old, &new);
    assert_one(
        &found,
        "FUNCTION_MUST_USE_ADDED",
        "sample_api::leaks",
        Severity::Review,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "modifier.added"),
            ("kind", "function"),
            ("name", "leaks"),
            ("modifier", "must-use"),
        ],
    );
    assert_eq!(
        found[0].message,
        "The function leaks must now have its result used. Callers that ignore it get a warning."
    );
}

#[test]
fn a_function_that_loses_must_use_is_not_reported() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::leaks")
        .modifiers
        .push("must_use".into());
    let new = sample();
    assert!(run("FUNCTION_MUST_USE_ADDED", &old, &new).is_empty());
}

#[test]
fn a_function_already_marked_must_use_is_not_reported() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::leaks")
        .modifiers
        .push("must_use".into());
    let new = old.clone();
    assert!(run("FUNCTION_MUST_USE_ADDED", &old, &new).is_empty());
}
