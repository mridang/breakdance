//! The Ruby default rule tests: a parameter default that changes, as a review finding.

use super::fixtures::*;
use super_ast::ir::rule::Severity;

#[test]
fn a_parameter_default_changing_is_a_review_finding_not_a_breaking_one() {
    let with = |d: &str| {
        method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![with_default(
                param("retries", ModelParam::Positional, true),
                d,
            )],
        )
    };
    let old = snapshot(vec![with("1")]);
    let new = snapshot(vec![with("2")]);
    let found = run("PARAMETER_DEFAULT_CHANGED", &old, &new);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].severity, Severity::Review);
}

#[test]
fn a_parameter_default_changing_is_a_finding() {
    let with = |d: &str| {
        method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![with_default(
                param("retries", ModelParam::Positional, true),
                d,
            )],
        )
    };
    let old = snapshot(vec![with("3")]);
    let new = snapshot(vec![with("5")]);
    let found = run("PARAMETER_DEFAULT_CHANGED", &old, &new);
    assert_eq!(
        messages(&found),
        ["public Method Client#run parameter retries default changed from 3 to 5"]
    );
}
