//! The Ruby member scope rule tests: a public member that moves between instance and singleton
//! scope.

use super::fixtures::*;

#[test]
fn an_instance_method_becoming_a_singleton_is_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "build",
        ModelVisibility::Public,
        vec![],
    )]);
    let new = snapshot(vec![singleton("Client", "build")]);
    let found = run("MEMBER_STATIC_ADDED", &old, &new);
    assert_eq!(
        messages(&found),
        ["The method build is now static. Code that uses it through an instance can fail."]
    );
    assert_eq!(found[0].rule, "MEMBER_STATIC_ADDED");
    let fact = &found[0].facts;
    assert_eq!(fact.code, Code::ModifierAdded);
    assert_eq!(fact.modifier.as_deref(), Some("static"));
    assert_eq!(
        (fact.kind.as_str(), fact.name.as_str()),
        ("method", "build")
    );
    assert_eq!(fact.owner.as_deref(), Some("Client"));
}

#[test]
fn a_singleton_becoming_an_instance_method_is_a_finding() {
    let old = snapshot(vec![singleton("Client", "build")]);
    let new = snapshot(vec![method(
        "Client",
        "build",
        ModelVisibility::Public,
        vec![],
    )]);
    let found = run("MEMBER_STATIC_REMOVED", &old, &new);
    assert_eq!(found.len(), 1);
    let fact = &found[0].facts;
    assert_eq!(fact.code, Code::ModifierRemoved);
    assert_eq!(fact.modifier.as_deref(), Some("static"));
    assert_eq!(
        (fact.kind.as_str(), fact.name.as_str()),
        ("method", "build")
    );
    assert_eq!(fact.owner.as_deref(), Some("Client"));
}
