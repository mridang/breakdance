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
    assert_eq!(fact.before.as_deref(), Some("positional_or_keyword"));
    assert_eq!(fact.after.as_deref(), Some("keyword_only"));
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
