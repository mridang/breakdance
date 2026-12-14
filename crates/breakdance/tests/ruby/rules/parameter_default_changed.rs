//! The Ruby default rule tests: a parameter default that changes, as a review finding.

use super::fixtures::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_parameter_default_changing_is_a_breaking_finding() {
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
    assert_eq!(found[0].severity, Severity::Breaking);
    let fact = &found[0].facts;
    assert_eq!(fact.code, Code::DefaultChanged);
    assert_eq!((fact.kind.as_str(), fact.name.as_str()), ("method", "run"));
    assert_eq!(fact.owner.as_deref(), Some("Client"));
    assert_eq!(fact.parameter.as_deref(), Some("retries"));
    assert_eq!(fact.before.as_deref(), Some("1"));
    assert_eq!(fact.after.as_deref(), Some("2"));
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
        [
            "The default of retries in the method run changed from 3 to 5. Calls that omit it behave differently."
        ]
    );
    assert_eq!(found[0].facts.before.as_deref(), Some("3"));
    assert_eq!(found[0].facts.after.as_deref(), Some("5"));
}

#[test]
fn a_parameter_default_changed_on_a_private_method_is_not_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Private,
        vec![with_default(
            param("retries", ModelParam::Positional, true),
            "1",
        )],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Private,
        vec![with_default(
            param("retries", ModelParam::Positional, true),
            "2",
        )],
    )]);
    assert!(run("PARAMETER_DEFAULT_CHANGED", &old, &new).is_empty());
}

#[test]
fn a_non_literal_default_that_is_textually_identical_is_not_a_finding() {
    for text in ["Time.now", "[]", "build_options(retries: 3)"] {
        let with = || {
            method(
                "Client",
                "run",
                ModelVisibility::Public,
                vec![with_default(
                    param("opts", ModelParam::Positional, true),
                    text,
                )],
            )
        };
        let found = run(
            "PARAMETER_DEFAULT_CHANGED",
            &snapshot(vec![with()]),
            &snapshot(vec![with()]),
        );
        assert!(found.is_empty(), "{text}");
    }
}

#[test]
fn a_non_literal_default_whose_only_difference_is_spacing_is_not_a_finding() {
    let with = |d: &str| {
        method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![with_default(param("opts", ModelParam::Positional, true), d)],
        )
    };
    let old = snapshot(vec![with("[1, 2]")]);
    let new = snapshot(vec![with("[1,2]")]);
    assert!(run("PARAMETER_DEFAULT_CHANGED", &old, &new).is_empty());
}

#[test]
fn a_default_whose_string_literal_contents_differ_is_a_finding() {
    let with = |d: &str| {
        method(
            "Client",
            "run",
            ModelVisibility::Public,
            vec![with_default(
                param("label", ModelParam::Positional, true),
                d,
            )],
        )
    };
    let old = snapshot(vec![with("\"a b\"")]);
    let new = snapshot(vec![with("\"a  b\"")]);
    assert_eq!(run("PARAMETER_DEFAULT_CHANGED", &old, &new).len(), 1);
}
