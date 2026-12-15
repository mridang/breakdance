//! The Ruby required rule tests: an optional parameter that becomes required.

use super::fixtures::*;

#[test]
fn an_optional_parameter_becoming_required_is_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![param("retries", ModelParam::Positional, true)],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![param("retries", ModelParam::Positional, false)],
    )]);
    let found = run("PARAMETER_REQUIRED_CHANGED", &old, &new);
    assert_eq!(
        messages(&found),
        ["The parameter retries of the method run is now required. Calls without it fail."]
    );
    let fact = &found[0].facts;
    assert_eq!(fact.code, Code::ParameterMadeRequired);
    assert_eq!((fact.kind.as_str(), fact.name.as_str()), ("method", "run"));
    assert_eq!(fact.owner.as_deref(), Some("Client"));
    assert_eq!(fact.parameter.as_deref(), Some("retries"));
}

#[test]
fn an_optional_parameter_of_a_private_method_becoming_required_is_not_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Private,
        vec![param("retries", ModelParam::Positional, true)],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Private,
        vec![param("retries", ModelParam::Positional, false)],
    )]);
    assert!(run("PARAMETER_REQUIRED_CHANGED", &old, &new).is_empty());
}

#[test]
fn an_optional_parameter_becoming_required_beside_an_added_required_one_is_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![
            param("ratio", ModelParam::Positional, false),
            param("precision", ModelParam::Positional, true),
        ],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![
            param("ratio", ModelParam::Positional, false),
            param("precision", ModelParam::Positional, false),
            param("locale", ModelParam::Positional, false),
        ],
    )]);
    let found = run("PARAMETER_REQUIRED_CHANGED", &old, &new);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].facts.parameter.as_deref(), Some("precision"));
}
