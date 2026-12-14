//! The Ruby parameter removal rule tests: positional, keyword and catch-all parameters a caller can
//! no longer pass.

use super::fixtures::*;

#[test]
fn a_removed_positional_parameter_is_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![
            param("a", ModelParam::Positional, false),
            param("b", ModelParam::Positional, false),
        ],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![param("a", ModelParam::Positional, false)],
    )]);
    let found = run("PARAMETER_DECLARATION_REMOVED", &old, &new);
    assert_eq!(
        messages(&found),
        ["The parameter b of the method run was removed. Calls that pass it fail."]
    );
    let fact = &found[0].facts;
    assert_eq!(fact.code, Code::ParameterRemoved);
    assert_eq!((fact.kind.as_str(), fact.name.as_str()), ("method", "run"));
    assert_eq!(fact.owner.as_deref(), Some("Client"));
    assert_eq!(fact.parameter.as_deref(), Some("b"));
}

#[test]
fn a_removed_keyword_parameter_is_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![
            param("x", ModelParam::Positional, false),
            param("retries", ModelParam::KeywordOnly, true),
        ],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![param("x", ModelParam::Positional, false)],
    )]);
    assert_eq!(
        messages(&run("PARAMETER_DECLARATION_REMOVED", &old, &new)),
        ["The parameter retries of the method run was removed. Calls that pass it fail."]
    );
}

#[test]
fn a_removed_keyword_is_fine_when_the_new_side_takes_any_keyword() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![param("retries", ModelParam::KeywordOnly, true)],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![param("opts", ModelParam::KeywordVariadic, false)],
    )]);
    assert!(run("PARAMETER_DECLARATION_REMOVED", &old, &new).is_empty());
}

#[test]
fn a_removed_parameter_of_a_private_method_is_not_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Private,
        vec![
            param("a", ModelParam::Positional, false),
            param("b", ModelParam::Positional, false),
        ],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Private,
        vec![param("a", ModelParam::Positional, false)],
    )]);
    assert!(run("PARAMETER_DECLARATION_REMOVED", &old, &new).is_empty());
}
