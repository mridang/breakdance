//! Member rules: instance and static changes, and members added to implementable or final classes.

use super::*;
use super_ast::model::Kind;

#[test]
fn an_instance_member_that_becomes_static_is_became_static() {
    let old = snapshot(vec![class("C"), method("C", "m", &[], None)]);
    let new = snapshot(vec![
        class("C"),
        with_modifiers(method("C", "m", &[], None), &["static"]),
    ]);
    assert_eq!(run("MEMBER_BECAME_STATIC", &old, &new).len(), 1);
    assert_eq!(run("MEMBER_BECAME_INSTANCE", &new, &old).len(), 1);
}

#[test]
fn a_member_added_to_an_abstract_class_is_added_to_implementable() {
    let abstract_c = with_modifiers(class("C"), &["abstract"]);
    let old = snapshot(vec![abstract_c.clone()]);
    let new = snapshot(vec![abstract_c, method("C", "extra", &[], None)]);
    assert_eq!(run("MEMBER_ADDED_TO_IMPLEMENTABLE", &old, &new).len(), 1);
}

#[test]
fn a_member_added_to_a_final_class_is_not_added_to_implementable() {
    let final_c = with_modifiers(class("C"), &["final"]);
    let old = snapshot(vec![final_c.clone()]);
    let new = snapshot(vec![final_c, method("C", "extra", &[], None)]);
    assert!(run("MEMBER_ADDED_TO_IMPLEMENTABLE", &old, &new).is_empty());
}
