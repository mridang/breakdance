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
    assert_eq!(run("PROPERTY_TYPE_CHANGED", &old, &new).len(), 1);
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
