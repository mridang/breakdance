//! The Ruby property type rule tests: a property whose declared type changes.

use super::fixtures::*;

#[test]
fn a_property_type_changing_is_a_finding() {
    let typed = |ty: &str| {
        let mut p = property("Client", "name", false);
        p.ty = Some(TypeRef::text(ty));
        p
    };
    let old = snapshot(vec![typed("String")]);
    let new = snapshot(vec![typed("Integer")]);
    let found = run("PROPERTY_TYPE_CHANGED", &old, &new);
    assert_eq!(found.len(), 1);
    let fact = &found[0].facts;
    assert_eq!(fact.code, Code::TypeChanged);
    assert_eq!(
        (fact.kind.as_str(), fact.name.as_str()),
        ("property", "name")
    );
    assert_eq!(fact.owner.as_deref(), Some("Client"));
    assert_eq!(fact.before.as_deref(), Some("String"));
    assert_eq!(fact.after.as_deref(), Some("Integer"));
}

#[test]
fn a_property_type_changing_on_a_private_property_is_not_a_finding() {
    let typed = |ty: &str| {
        let mut p = property("Client", "name", false);
        p.visibility = ModelVisibility::Private;
        p.ty = Some(TypeRef::text(ty));
        p
    };
    let old = snapshot(vec![typed("String")]);
    let new = snapshot(vec![typed("Integer")]);
    assert!(run("PROPERTY_TYPE_CHANGED", &old, &new).is_empty());
}
