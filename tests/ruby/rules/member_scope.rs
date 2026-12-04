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
    let found = run("MEMBER_BECAME_STATIC", &old, &new);
    assert_eq!(
        messages(&found),
        ["public Method Client#build became static"]
    );
    assert_eq!(found[0].rule, "MEMBER_BECAME_STATIC");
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
    assert_eq!(run("MEMBER_BECAME_INSTANCE", &old, &new).len(), 1);
}
