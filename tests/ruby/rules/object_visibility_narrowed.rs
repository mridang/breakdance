//! The Ruby visibility rule tests: a public member narrowed to protected or private.

use super::fixtures::*;

#[test]
fn narrowing_public_to_private_is_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "secret",
        ModelVisibility::Public,
        vec![],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "secret",
        ModelVisibility::Private,
        vec![],
    )]);
    let found = run("OBJECT_VISIBILITY_NARROWED", &old, &new);
    assert_eq!(
        messages(&found),
        ["public Method Client#secret was narrowed from public to private"]
    );
    assert_eq!(found[0].rule, "OBJECT_VISIBILITY_NARROWED");
}

#[test]
fn narrowing_public_to_protected_is_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Protected,
        vec![],
    )]);
    assert_eq!(run("OBJECT_VISIBILITY_NARROWED", &old, &new).len(), 1);
}

#[test]
fn widening_private_to_public_is_not_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Private,
        vec![],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![],
    )]);
    assert!(run("OBJECT_VISIBILITY_NARROWED", &old, &new).is_empty());
}

#[test]
fn an_unknown_visibility_is_not_compared() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Public,
        vec![],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Unknown,
        vec![],
    )]);
    assert!(run("OBJECT_VISIBILITY_NARROWED", &old, &new).is_empty());
}
