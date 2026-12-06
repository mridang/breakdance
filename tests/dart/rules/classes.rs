//! Class rules: becoming abstract or final, and changing into another kind.

use super::*;
use breakdance::model::Kind;

#[test]
fn a_class_that_becomes_abstract_is_became_abstract() {
    let old = snapshot(vec![class("C")]);
    let new = snapshot(vec![with_modifiers(class("C"), &["abstract"])]);
    assert_eq!(run("CLASS_ABSTRACT_ADDED", &old, &new).len(), 1);
}

#[test]
fn a_class_that_becomes_final_is_became_final() {
    let old = snapshot(vec![class("C")]);
    let new = snapshot(vec![with_modifiers(class("C"), &["final"])]);
    assert_eq!(run("CLASS_FINAL_ADDED", &old, &new).len(), 1);
    assert!(run("CLASS_FINAL_ADDED", &new, &old).is_empty());
}

#[test]
fn a_class_that_becomes_an_enum_is_changed_kind() {
    let old = snapshot(vec![class("C")]);
    let new = snapshot(vec![public(Symbol::new("pkg.C", Kind::Enum, "C"))]);
    let findings = run("OBJECT_KIND_CHANGED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert!(findings[0].message.contains("Enum"));
}
