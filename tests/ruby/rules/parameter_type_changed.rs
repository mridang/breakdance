//! The Ruby parameter type rule tests: a parameter whose declared type changes.

use super::fixtures::*;

#[test]
fn a_changed_parameter_type_is_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "greet",
        ModelVisibility::Public,
        vec![typed(
            param("name", ModelParam::Positional, false),
            "Integer",
        )],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "greet",
        ModelVisibility::Public,
        vec![typed(
            param("name", ModelParam::Positional, false),
            "String",
        )],
    )]);
    assert_eq!(
        messages(&run("PARAMETER_TYPE_CHANGED", &old, &new)),
        ["public Method Client#greet parameter name changed type from Integer to String"]
    );
}

#[test]
fn an_unchanged_parameter_type_is_not_a_finding() {
    let same = || {
        snapshot(vec![method(
            "Client",
            "greet",
            ModelVisibility::Public,
            vec![typed(
                param("name", ModelParam::Positional, false),
                "String",
            )],
        )])
    };
    assert!(run("PARAMETER_TYPE_CHANGED", &same(), &same()).is_empty());
}

#[test]
fn a_parameter_type_changed_on_a_private_method_is_not_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Private,
        vec![typed(
            param("name", ModelParam::Positional, false),
            "String",
        )],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Private,
        vec![typed(
            param("name", ModelParam::Positional, false),
            "Integer",
        )],
    )]);
    assert!(run("PARAMETER_TYPE_CHANGED", &old, &new).is_empty());
}
