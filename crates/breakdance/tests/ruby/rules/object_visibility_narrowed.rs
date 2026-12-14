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
        [
            "The method secret changed from public to private. Some outside code can no longer use it as before."
        ]
    );
    assert_eq!(found[0].rule, "OBJECT_VISIBILITY_NARROWED");
    let fact = &found[0].facts;
    assert_eq!(fact.code, Code::AccessReduced);
    assert_eq!(
        (fact.kind.as_str(), fact.name.as_str()),
        ("method", "secret")
    );
    assert_eq!(fact.owner.as_deref(), Some("Client"));
    assert_eq!(fact.before.as_deref(), Some("public"));
    assert_eq!(fact.after.as_deref(), Some("private"));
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
