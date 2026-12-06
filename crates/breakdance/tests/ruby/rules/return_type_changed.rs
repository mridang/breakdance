//! The Ruby return rule tests: a method whose declared return type changes.

use super::fixtures::*;

#[test]
fn a_return_type_changing_is_a_finding() {
    let old = snapshot(vec![returning(
        method("Client", "name", ModelVisibility::Public, vec![]),
        "String",
    )]);
    let new = snapshot(vec![returning(
        method("Client", "name", ModelVisibility::Public, vec![]),
        "Integer",
    )]);
    assert_eq!(run("RETURN_TYPE_CHANGED", &old, &new).len(), 1);
}

#[test]
fn a_return_type_changing_on_a_private_method_is_not_a_finding() {
    let old = snapshot(vec![returning(
        method("Client", "name", ModelVisibility::Private, vec![]),
        "String",
    )]);
    let new = snapshot(vec![returning(
        method("Client", "name", ModelVisibility::Private, vec![]),
        "Integer",
    )]);
    assert!(run("RETURN_TYPE_CHANGED", &old, &new).is_empty());
}
