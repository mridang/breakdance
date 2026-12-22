//! Member rules: instance and static changes, and members added to implementable or final classes.

use super::*;
use breakdance::ir::rule::Severity;
use breakdance::model::Kind;

#[test]
fn an_instance_member_that_becomes_static_is_became_static() {
    let old = snapshot(vec![class("C"), method("C", "m", &[], None)]);
    let new = snapshot(vec![
        class("C"),
        with_modifiers(method("C", "m", &[], None), &["static"]),
    ]);
    let added = run("MEMBER_STATIC_ADDED", &old, &new);
    assert_eq!(added.len(), 1);
    assert_eq!(added[0].facts.code, Code::ModifierAdded);
    assert_eq!(added[0].facts.modifier.as_deref(), Some("static"));
    assert_eq!(added[0].facts.kind, "method");
    assert_eq!(added[0].facts.name, "m");
    let removed = run("MEMBER_STATIC_REMOVED", &new, &old);
    assert_eq!(removed.len(), 1);
    assert_eq!(removed[0].facts.code, Code::ModifierRemoved);
    assert_eq!(removed[0].facts.modifier.as_deref(), Some("static"));
    assert_eq!(removed[0].facts.name, "m");
}

#[test]
fn a_member_added_to_an_interface_class_is_added_to_implementable() {
    let interface_c = with_modifiers(class("C"), &["abstract", "interface"]);
    let old = snapshot(vec![interface_c.clone()]);
    let new = snapshot(vec![interface_c, method("C", "extra", &[], None)]);
    let findings = run("INTERFACE_MEMBER_ADDED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::MemberRequirementAdded);
    assert_eq!(findings[0].facts.owner.as_deref(), Some("pkg.C"));
    assert_eq!(findings[0].facts.kind, "method");
    assert_eq!(findings[0].facts.name, "extra");
    assert!(run("ABSTRACT_CLASS_MEMBER_ADDED", &old, &new).is_empty());
}

#[test]
fn a_member_added_to_an_interface_type_is_added_to_implementable() {
    let interface = public(Symbol::new("pkg.C", Kind::Interface, "C"));
    let old = snapshot(vec![interface.clone()]);
    let new = snapshot(vec![interface, method("C", "extra", &[], None)]);
    assert_eq!(run("INTERFACE_MEMBER_ADDED", &old, &new).len(), 1);
    assert!(run("ABSTRACT_CLASS_MEMBER_ADDED", &old, &new).is_empty());
}

#[test]
fn a_member_added_to_an_abstract_class_is_a_review_row_not_a_break() {
    let abstract_c = with_modifiers(class("C"), &["abstract"]);
    let old = snapshot(vec![abstract_c.clone()]);
    let new = snapshot(vec![abstract_c, method("C", "extra", &[], None)]);
    assert!(run("INTERFACE_MEMBER_ADDED", &old, &new).is_empty());
    let findings = run("ABSTRACT_CLASS_MEMBER_ADDED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].severity, Severity::Review);
    assert_eq!(findings[0].facts.code, Code::MemberRequirementAdded);
    assert_eq!(findings[0].facts.owner.as_deref(), Some("pkg.C"));
    assert_eq!(findings[0].facts.name, "extra");
}

#[test]
fn a_member_of_a_class_new_to_the_snapshot_is_not_added_to_implementable() {
    let old = snapshot(vec![class("Other")]);
    for words in [&["abstract"][..], &["abstract", "interface"][..]] {
        let abstract_c = with_modifiers(class("C"), words);
        let new = snapshot(vec![abstract_c, method("C", "extra", &[], None)]);
        assert!(run("INTERFACE_MEMBER_ADDED", &old, &new).is_empty());
        assert!(run("ABSTRACT_CLASS_MEMBER_ADDED", &old, &new).is_empty());
    }
}

#[test]
fn a_member_added_to_a_class_that_was_final_is_not_added_to_implementable() {
    let final_c = with_modifiers(class("C"), &["final"]);
    let old = snapshot(vec![final_c]);
    for words in [&["abstract"][..], &["abstract", "interface"][..]] {
        let abstract_c = with_modifiers(class("C"), words);
        let new = snapshot(vec![abstract_c, method("C", "extra", &[], None)]);
        assert!(run("INTERFACE_MEMBER_ADDED", &old, &new).is_empty());
        assert!(run("ABSTRACT_CLASS_MEMBER_ADDED", &old, &new).is_empty());
    }
}

#[test]
fn a_member_added_to_a_final_class_is_not_added_to_implementable() {
    let final_c = with_modifiers(class("C"), &["final"]);
    let old = snapshot(vec![final_c.clone()]);
    let new = snapshot(vec![final_c, method("C", "extra", &[], None)]);
    assert!(run("INTERFACE_MEMBER_ADDED", &old, &new).is_empty());
    assert!(run("ABSTRACT_CLASS_MEMBER_ADDED", &old, &new).is_empty());
}

#[test]
fn a_concrete_member_of_an_abstract_class_that_becomes_abstract_is_member_became_abstract() {
    let abstract_c = with_modifiers(class("C"), &["abstract"]);
    let old = snapshot(vec![abstract_c.clone(), method("C", "m", &[], None)]);
    let new = snapshot(vec![
        abstract_c.clone(),
        with_modifiers(method("C", "m", &[], None), &["abstract"]),
    ]);
    let findings = run("MEMBER_BECAME_ABSTRACT", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::ModifierAdded);
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("abstract"));
    assert_eq!(findings[0].facts.kind, "method");
    assert_eq!(findings[0].facts.name, "m");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("pkg.C"));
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
    assert_eq!(findings[0].facts.code, Code::ModifierAdded);
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("must-use"));
    assert_eq!(findings[0].facts.name, "m");
    assert!(run("USE_RESULT_ADDED", &flagged(true), &flagged(true)).is_empty());
    assert!(run("USE_RESULT_ADDED", &flagged(true), &flagged(false)).is_empty());
}
