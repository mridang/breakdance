//! Visibility and signatures of protected and private members.

use super::*;

#[test]
fn a_protected_member_of_a_final_class_going_private_is_not_breaking() {
    let final_class = modified(class("A"), &["final"]);
    let old = vec![
        final_class.clone(),
        member("A", "p", Kind::Property, Vis::Protected),
    ];
    let new = vec![final_class, member("A", "p", Kind::Property, Vis::Private)];
    assert!(run("PROPERTY_VISIBILITY_NARROWED", old, new).is_empty());
}

#[test]
fn a_private_method_is_not_checked_for_its_signature() {
    let old = vec![callable(
        "A",
        "m",
        Vis::Private,
        vec![param("x", ParamKind::Positional, Some("int"))],
        None,
    )];
    let new = vec![callable(
        "A",
        "m",
        Vis::Private,
        vec![param("x", ParamKind::Positional, Some("string"))],
        None,
    )];
    assert!(run("PARAMETER_TYPE_CHANGED", old, new).is_empty());
}

#[test]
fn a_private_method_becoming_final_is_not_breaking() {
    let old = vec![callable("A", "m", Vis::Private, vec![], None)];
    let new = vec![modified(
        callable("A", "m", Vis::Private, vec![], None),
        &["final"],
    )];
    assert!(run("METHOD_FINAL_ADDED", old, new).is_empty());
}

#[test]
fn a_private_property_changing_its_default_is_not_breaking() {
    let old = vec![valued(member("A", "$p", Kind::Property, Vis::Private), "1")];
    let new = vec![valued(member("A", "$p", Kind::Property, Vis::Private), "2")];
    assert!(run("PROPERTY_DEFAULT_CHANGED", old, new).is_empty());
}
