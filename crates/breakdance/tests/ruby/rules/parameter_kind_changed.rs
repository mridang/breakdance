//! The Ruby parameter kind rule tests: a parameter whose kind changes.

use super::fixtures::*;

#[test]
fn a_positional_parameter_becoming_a_keyword_is_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![param("retries", ModelParam::Positional, false)],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![param("retries", ModelParam::KeywordOnly, false)],
    )]);
    let found = run("PARAMETER_KIND_CHANGED", &old, &new);
    assert_eq!(found.len(), 1);
    let fact = &found[0].facts;
    assert_eq!(fact.code, Code::ParameterPassingChanged);
    assert_eq!((fact.kind.as_str(), fact.name.as_str()), ("method", "run"));
    assert_eq!(fact.owner.as_deref(), Some("Client"));
    assert_eq!(fact.parameter.as_deref(), Some("retries"));
    assert_eq!(fact.before.as_deref(), Some("positional"));
    assert_eq!(fact.after.as_deref(), Some("keyword"));
}

#[test]
fn a_parameter_of_a_private_method_becoming_a_keyword_is_not_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Private,
        vec![param("retries", ModelParam::Positional, false)],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Private,
        vec![param("retries", ModelParam::KeywordOnly, false)],
    )]);
    assert!(run("PARAMETER_KIND_CHANGED", &old, &new).is_empty());
}

fn one_param(name: &str, kind: ModelParam, optional: bool) -> Snapshot {
    snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![
            param("a", ModelParam::Positional, false),
            param(name, kind, optional),
        ],
    )])
}

#[test]
fn a_positional_becoming_a_keyword_is_one_finding_and_no_removal_or_addition() {
    let old = one_param("b", ModelParam::Positional, false);
    let new = one_param("b", ModelParam::KeywordOnly, false);
    assert_eq!(run("PARAMETER_KIND_CHANGED", &old, &new).len(), 1);
    assert!(run("PARAMETER_DECLARATION_REMOVED", &old, &new).is_empty());
    assert!(run("PARAMETER_REQUIRED_ADDED", &old, &new).is_empty());
}

#[test]
fn a_keyword_becoming_a_positional_is_one_finding_and_no_removal_or_addition() {
    let old = one_param("b", ModelParam::KeywordOnly, false);
    let new = one_param("b", ModelParam::Positional, false);
    assert_eq!(run("PARAMETER_KIND_CHANGED", &old, &new).len(), 1);
    assert!(run("PARAMETER_DECLARATION_REMOVED", &old, &new).is_empty());
    assert!(run("PARAMETER_REQUIRED_ADDED", &old, &new).is_empty());
}

#[test]
fn a_rest_parameter_becoming_a_keyword_rest_is_one_finding_in_ruby_words() {
    let old = one_param("args", ModelParam::Variadic, true);
    let new = one_param("opts", ModelParam::KeywordVariadic, true);
    let found = run("PARAMETER_KIND_CHANGED", &old, &new);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].facts.before.as_deref(), Some("*args"));
    assert_eq!(found[0].facts.after.as_deref(), Some("**opts"));
    assert!(run("PARAMETER_DECLARATION_REMOVED", &old, &new).is_empty());
}
