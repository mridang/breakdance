//! TypeScript rule tests: type parameters renamed or added, and the types that name them.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use breakdance::languages::typescript::rules::*;
use breakdance::model::*;

/// The member with the type parameters in scope, each `(name, default)`.
fn scoped(mut s: Symbol, scope: &[(&str, Option<&str>)]) -> Symbol {
    s.ext.insert("type_scope".into(), serde_json::json!(scope));
    s
}

/// An interface `Box` with one property `v` of the given type, and the type parameters in scope.
fn boxed(ty: &str, scope: &[(&str, Option<&str>)]) -> Snapshot {
    let mut v = member(Some("Box"), "v", Kind::Property);
    v.ty = Some(TypeRef::text(ty));
    snapshot(vec![
        scoped(member(None, "Box", Kind::Interface), scope),
        scoped(v, scope),
    ])
}

#[test]
fn a_renamed_type_parameter_leaves_the_property_type_unchanged() {
    let old = boxed("T", &[("T", None)]);
    let new = boxed("Item", &[("Item", None)]);
    assert!(run(&PropertyTypeChanged, &old, &new).is_empty());
}

#[test]
fn swapped_type_parameters_leave_the_member_types_to_the_owner() {
    let old = boxed("A", &[("A", None), ("B", None)]);
    let new = boxed("A", &[("B", None), ("A", None)]);
    assert!(run(&PropertyTypeChanged, &old, &new).is_empty());
}

#[test]
fn a_property_retyped_to_another_type_after_a_rename_is_reported() {
    let old = boxed("T", &[("T", None)]);
    let new = boxed("number", &[("Item", None)]);
    assert_eq!(run(&PropertyTypeChanged, &old, &new).len(), 1);
}

#[test]
fn a_type_parameter_added_with_a_default_that_keeps_the_old_type_is_not_a_change() {
    let old = boxed("string", &[]);
    let new = boxed("T", &[("T", Some("string"))]);
    assert!(run(&PropertyTypeChanged, &old, &new).is_empty());
}

#[test]
fn a_type_parameter_added_with_a_default_that_differs_from_the_old_type_is_reported() {
    let old = boxed("string", &[]);
    let new = boxed("T", &[("T", Some("number"))]);
    assert_eq!(run(&PropertyTypeChanged, &old, &new).len(), 1);
}

#[test]
fn a_type_parameter_added_without_a_default_is_reported() {
    let old = boxed("string", &[]);
    let new = boxed("T", &[("T", None)]);
    assert_eq!(run(&PropertyTypeChanged, &old, &new).len(), 1);
}

fn constructed(returns: &str, scope: &[(&str, Option<&str>)]) -> Snapshot {
    let mut ctor = callable(Some("Box"), "constructor", &[], Some(returns));
    ctor.id = "Box.constructor()".into();
    ctor.kind = Kind::Constructor;
    snapshot(vec![
        scoped(member(None, "Box", Kind::Class), scope),
        scoped(ctor, scope),
    ])
}

#[test]
fn a_constructor_returning_the_class_with_its_added_default_argument_is_the_same_type() {
    let mut old = constructed("Box", &[]);
    let mut new = constructed("Box<T>", &[("T", Some("number"))]);
    for snap in [&mut old, &mut new] {
        snap.symbols[0]
            .ext
            .insert("type_alias_defaults.Box".into(), serde_json::json!([null]));
    }
    new.symbols[1].ext.insert(
        "type_alias_defaults.Box".into(),
        serde_json::json!(["number"]),
    );
    assert!(run(&ReturnTypeChanged, &old, &new).is_empty());
}

#[test]
fn a_property_retyped_to_another_type_parameter_is_still_reported() {
    let pair = |ty: &str| {
        let scope: &[(&str, Option<&str>)] = &[("A", None), ("B", None)];
        let mut a = member(Some("Pair"), "a", Kind::Property);
        a.ty = Some(TypeRef::text(ty));
        snapshot(vec![
            scoped(member(None, "Pair", Kind::Interface), scope),
            scoped(a, scope),
        ])
    };
    assert_eq!(run(&PropertyTypeChanged, &pair("A"), &pair("B")).len(), 1);
}

#[test]
fn a_constructor_is_not_reported_when_its_class_loses_a_type_parameter() {
    let old = constructed("Box<A, B>", &[("A", None), ("B", None)]);
    let new = constructed("Box<A>", &[("A", None)]);
    assert!(run(&ReturnTypeChanged, &old, &new).is_empty());
}

#[test]
fn a_constructor_returning_another_class_is_still_reported() {
    let old = constructed("Box<A>", &[("A", None)]);
    let new = constructed("Crate<A>", &[("A", None)]);
    assert_eq!(run(&ReturnTypeChanged, &old, &new).len(), 1);
}
