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
    let found = run("RETURN_TYPE_CHANGED", &old, &new);
    assert_eq!(found.len(), 1);
    let fact = &found[0].facts;
    assert_eq!(fact.code, Code::ReturnTypeChanged);
    assert_eq!((fact.kind.as_str(), fact.name.as_str()), ("method", "name"));
    assert_eq!(fact.owner.as_deref(), Some("Client"));
    assert_eq!(fact.before.as_deref(), Some("String"));
    assert_eq!(fact.after.as_deref(), Some("Integer"));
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
