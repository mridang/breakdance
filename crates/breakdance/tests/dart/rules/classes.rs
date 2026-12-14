//! Class rules: becoming abstract or final, and changing into another kind.

use super::*;
use breakdance::model::Kind;

#[test]
fn a_class_that_becomes_abstract_is_became_abstract() {
    let old = snapshot(vec![class("C")]);
    let new = snapshot(vec![with_modifiers(class("C"), &["abstract"])]);
    let findings = run("CLASS_ABSTRACT_ADDED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::ModifierAdded);
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("abstract"));
    assert_eq!(findings[0].facts.kind, "class");
    assert_eq!(findings[0].facts.name, "C");
}

#[test]
fn a_class_that_becomes_final_is_became_final() {
    let old = snapshot(vec![class("C")]);
    let new = snapshot(vec![with_modifiers(class("C"), &["final"])]);
    let findings = run("CLASS_FINAL_ADDED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::ModifierAdded);
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("final"));
    assert_eq!(findings[0].facts.name, "C");
    assert!(run("CLASS_FINAL_ADDED", &new, &old).is_empty());
}

#[test]
fn a_class_that_becomes_an_enum_is_changed_kind() {
    let old = snapshot(vec![class("C")]);
    let new = snapshot(vec![public(Symbol::new("pkg.C", Kind::Enum, "C"))]);
    let findings = run("OBJECT_KIND_CHANGED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert!(findings[0].message.contains("Enum"));
    assert_eq!(findings[0].facts.code, Code::DeclarationKindChanged);
    assert_eq!(findings[0].facts.name, "C");
    assert_eq!(findings[0].facts.after.as_deref(), Some("Enum"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("Class"));
}
