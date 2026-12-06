//! Member rules: instance and static changes, and members added to implementable or final classes.

use super::*;

#[test]
fn an_instance_member_that_becomes_static_is_became_static() {
    let old = snapshot(vec![class("C"), method("C", "m", &[], None)]);
    let new = snapshot(vec![
        class("C"),
        with_modifiers(method("C", "m", &[], None), &["static"]),
    ]);
    assert_eq!(run("MEMBER_STATIC_ADDED", &old, &new).len(), 1);
    assert_eq!(run("MEMBER_STATIC_REMOVED", &new, &old).len(), 1);
}

#[test]
fn a_member_added_to_an_abstract_class_is_added_to_implementable() {
    let abstract_c = with_modifiers(class("C"), &["abstract"]);
    let old = snapshot(vec![abstract_c.clone()]);
    let new = snapshot(vec![abstract_c, method("C", "extra", &[], None)]);
    assert_eq!(run("INTERFACE_MEMBER_ADDED", &old, &new).len(), 1);
}

#[test]
fn a_member_of_a_class_new_to_the_snapshot_is_not_added_to_implementable() {
    let old = snapshot(vec![class("Other")]);
    let abstract_c = with_modifiers(class("C"), &["abstract"]);
    let new = snapshot(vec![abstract_c, method("C", "extra", &[], None)]);
    assert!(run("INTERFACE_MEMBER_ADDED", &old, &new).is_empty());
}

#[test]
fn a_member_added_to_a_class_that_was_final_is_not_added_to_implementable() {
    let final_c = with_modifiers(class("C"), &["final"]);
    let abstract_c = with_modifiers(class("C"), &["abstract"]);
    let old = snapshot(vec![final_c]);
    let new = snapshot(vec![abstract_c, method("C", "extra", &[], None)]);
    assert!(run("INTERFACE_MEMBER_ADDED", &old, &new).is_empty());
}

#[test]
fn a_member_added_to_a_final_class_is_not_added_to_implementable() {
    let final_c = with_modifiers(class("C"), &["final"]);
    let old = snapshot(vec![final_c.clone()]);
    let new = snapshot(vec![final_c, method("C", "extra", &[], None)]);
    assert!(run("INTERFACE_MEMBER_ADDED", &old, &new).is_empty());
}

#[test]
fn a_concrete_member_of_an_abstract_class_that_becomes_abstract_is_member_became_abstract() {
    let abstract_c = with_modifiers(class("C"), &["abstract"]);
    let old = snapshot(vec![abstract_c.clone(), method("C", "m", &[], None)]);
    let new = snapshot(vec![
        abstract_c.clone(),
        with_modifiers(method("C", "m", &[], None), &["abstract"]),
    ]);
    assert_eq!(run("MEMBER_BECAME_ABSTRACT", &old, &new).len(), 1);
    assert!(run("MEMBER_BECAME_ABSTRACT", &new, &new).is_empty());
    assert!(run("MEMBER_BECAME_ABSTRACT", &new, &old).is_empty());
}

#[test]
fn a_class_that_becomes_abstract_is_not_a_member_became_abstract() {
    let old = snapshot(vec![class("C")]);
    let new = snapshot(vec![with_modifiers(class("C"), &["abstract"])]);
    assert_eq!(run("CLASS_ABSTRACT_ADDED", &old, &new).len(), 1);
    assert!(run("MEMBER_BECAME_ABSTRACT", &old, &new).is_empty());
}

#[test]
fn a_callable_that_gains_use_result_is_use_result_added() {
    let flagged = |on: bool| {
        let mut m = method("C", "m", &[], Some("int"));
        if on {
            m.ext.insert("use_result".into(), serde_json::json!(true));
        }
        snapshot(vec![class("C"), m])
    };
    let findings = run("USE_RESULT_ADDED", &flagged(false), &flagged(true));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "pkg.C.m");
    assert!(run("USE_RESULT_ADDED", &flagged(true), &flagged(true)).is_empty());
    assert!(run("USE_RESULT_ADDED", &flagged(true), &flagged(false)).is_empty());
}
