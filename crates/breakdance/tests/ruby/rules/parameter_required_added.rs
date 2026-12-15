//! The Ruby required-parameter rule tests: parameters a caller must now pass.

use super::fixtures::*;

mod keyword;

#[test]
fn adding_an_optional_positional_parameter_is_not_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![param("a", ModelParam::Positional, false)],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![
            param("a", ModelParam::Positional, false),
            param("b", ModelParam::Positional, true),
        ],
    )]);
    assert!(run("PARAMETER_REQUIRED_ADDED", &old, &new).is_empty());
    assert!(run("PARAMETER_DECLARATION_REMOVED", &old, &new).is_empty());
}

#[test]
fn adding_a_required_positional_parameter_is_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![param("a", ModelParam::Positional, false)],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![
            param("a", ModelParam::Positional, false),
            param("b", ModelParam::Positional, false),
        ],
    )]);
    assert_eq!(
        messages(&run("PARAMETER_REQUIRED_ADDED", &old, &new)),
        ["The method run has a new parameter b. Calls written for the old signature can fail."]
    );
    let found = run("PARAMETER_REQUIRED_ADDED", &old, &new);
    let fact = &found[0].facts;
    assert_eq!(fact.code, Code::ParameterAdded);
    assert_eq!((fact.kind.as_str(), fact.name.as_str()), ("method", "run"));
    assert_eq!(fact.owner.as_deref(), Some("Client"));
    assert_eq!(fact.parameter.as_deref(), Some("b"));
}

#[test]
fn adding_a_required_keyword_is_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![param("x", ModelParam::Positional, false)],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![
            param("x", ModelParam::Positional, false),
            param("token", ModelParam::KeywordOnly, false),
        ],
    )]);
    assert_eq!(
        messages(&run("PARAMETER_REQUIRED_ADDED", &old, &new)),
        ["The method run has a new parameter token. Calls written for the old signature can fail."]
    );
    let found = run("PARAMETER_REQUIRED_ADDED", &old, &new);
    assert_eq!(found[0].facts.code, Code::ParameterAdded);
    assert_eq!(found[0].facts.parameter.as_deref(), Some("token"));
}

#[test]
fn adding_an_optional_keyword_is_not_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![param("retries", ModelParam::KeywordOnly, true)],
    )]);
    assert!(run("PARAMETER_REQUIRED_ADDED", &old, &new).is_empty());
}

#[test]
fn a_required_parameter_added_to_a_private_method_is_not_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Private,
        vec![param("a", ModelParam::Positional, false)],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Private,
        vec![
            param("a", ModelParam::Positional, false),
            param("b", ModelParam::Positional, false),
        ],
    )]);
    assert!(run("PARAMETER_REQUIRED_ADDED", &old, &new).is_empty());
}

#[test]
fn a_required_parameter_added_after_a_defaulted_one_names_the_new_parameter() {
    let old = snapshot(vec![method(
        "Client",
        "initialize",
        ModelVisibility::Public,
        vec![param("options", ModelParam::Positional, true)],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "initialize",
        ModelVisibility::Public,
        vec![
            param("options", ModelParam::Positional, false),
            param("theme", ModelParam::Positional, false),
        ],
    )]);
    let found = run("PARAMETER_REQUIRED_ADDED", &old, &new);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].facts.parameter.as_deref(), Some("theme"));
    let made = run("PARAMETER_REQUIRED_CHANGED", &old, &new);
    assert_eq!(made.len(), 1);
    assert_eq!(made[0].facts.parameter.as_deref(), Some("options"));
}
