//! Breakages of a public type's access and supertypes, and types left to OBJECT_REMOVED.

use super::builders::*;
use super::support::*;
use super_ast::ir::rules::object_removed::ObjectRemoved;
use super_ast::languages::java::rules::class_less_accessible::ClassLessAccessible;
use super_ast::languages::java::rules::class_type_changed::ClassTypeChanged;
use super_ast::languages::java::rules::supertype_removed::SupertypeRemoved;

#[test]
fn a_public_class_that_becomes_package_private_is_reported() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![class("p.A", "internal", &[])]);
    assert_eq!(reported(&run(&ClassLessAccessible, &old, &new)), ["p.A"]);
}

#[test]
fn a_class_nested_in_a_non_public_container_is_not_checked() {
    let old = snapshot(vec![
        class("p.Outer", "internal", &[]),
        sym("p.Outer.A", "class", "public", Some("p.Outer"), &[]),
    ]);
    let new = snapshot(vec![
        class("p.Outer", "internal", &[]),
        sym("p.Outer.A", "class", "private", Some("p.Outer"), &[]),
    ]);
    assert!(run(&ClassLessAccessible, &old, &new).is_empty());
}

#[test]
fn a_removed_supertype_is_reported() {
    let old = snapshot(vec![with_supers(
        class("p.A", "public", &[]),
        "extends",
        &["p.Base"],
    )]);
    let new = snapshot(vec![class("p.A", "public", &[])]);
    assert_eq!(reported(&run(&SupertypeRemoved, &old, &new)), ["p.A"]);
}

#[test]
fn a_supertype_still_reached_through_a_new_supertype_is_not_reported() {
    let old = snapshot(vec![
        with_supers(class("p.A", "public", &[]), "extends", &["p.Base"]),
        class("p.Base", "public", &[]),
    ]);
    let new = snapshot(vec![
        with_supers(class("p.A", "public", &[]), "extends", &["p.Mid"]),
        with_supers(class("p.Mid", "public", &[]), "extends", &["p.Base"]),
        class("p.Base", "public", &[]),
    ]);
    assert!(run(&SupertypeRemoved, &old, &new).is_empty());
}

#[test]
fn a_type_removed_from_the_new_side_is_left_to_object_removed() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![]);
    assert!(run(&ClassTypeChanged, &old, &new).is_empty());
    assert!(run(&SupertypeRemoved, &old, &new).is_empty());
    assert_eq!(reported(&run(&ObjectRemoved, &old, &new)), ["p.A"]);
}
