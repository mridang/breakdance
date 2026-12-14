//! Breaking-change rule tests for the .NET adapter.

use crate::common::rules::*;
use breakdance::ir::rule::Severity;
use breakdance::ir::taxonomy::Code;

#[test]
fn sealing_a_public_class_is_breaking() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, CLIENT).modifiers.push("sealed".into());
    let finding = only_one(&of("OBJECT_SEALED_ADDED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Breaking);
    assert_eq!(
        finding.message,
        "The class Client is now sealed. Outside code can no longer extend or implement it."
    );
    assert_eq!(finding.facts.code, Code::ModifierAdded);
    assert_eq!(finding.facts.modifier.as_deref(), Some("sealed"));
    assert_eq!(finding.facts.name, "Client");
    assert_eq!(finding.facts.kind, "class");
}

#[test]
fn making_a_method_abstract_is_breaking() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, FETCH).modifiers.push("abstract".into());
    let finding = only_one(&of("OBJECT_ABSTRACT_ADDED", &old, &new)).clone();
    assert_eq!(finding.facts.code, Code::ModifierAdded);
    assert_eq!(finding.facts.modifier.as_deref(), Some("abstract"));
    assert_eq!(finding.facts.name, "Fetch");
    assert_eq!(finding.facts.kind, "method");
    assert_eq!(finding.facts.owner.as_deref(), Some(CLIENT));
}

#[test]
fn removing_virtual_is_breaking() {
    let mut old = fixture();
    sym(&mut old, FETCH).modifiers.push("virtual".into());
    let new = fixture();
    let finding = only_one(&of("MEMBER_VIRTUAL_REMOVED", &old, &new)).clone();
    assert_eq!(finding.facts.code, Code::ModifierRemoved);
    assert_eq!(finding.facts.modifier.as_deref(), Some("virtual"));
    assert_eq!(finding.facts.name, "Fetch");
}

#[test]
fn becoming_static_is_breaking() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, FETCH).modifiers.push("static".into());
    let finding = only_one(&of("MEMBER_STATIC_CHANGED", &old, &new)).clone();
    assert_eq!(finding.facts.code, Code::ModifierAdded);
    assert_eq!(finding.facts.modifier.as_deref(), Some("static"));
    assert_eq!(finding.facts.name, "Fetch");
}

#[test]
fn becoming_instance_is_breaking_as_a_removed_static() {
    let mut old = fixture();
    sym(&mut old, FETCH).modifiers.push("static".into());
    let new = fixture();
    let finding = only_one(&of("MEMBER_STATIC_CHANGED", &old, &new)).clone();
    assert_eq!(finding.facts.code, Code::ModifierRemoved);
    assert_eq!(finding.facts.modifier.as_deref(), Some("static"));
    assert_eq!(finding.facts.name, "Fetch");
}

#[test]
fn a_method_that_starts_returning_by_reference_is_breaking() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, FETCH).modifiers.push("ref".into());
    let finding = only_one(&of("RETURN_REFERENCE_CHANGED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Breaking);
    assert_eq!(finding.facts.code, Code::ReturnPassingChanged);
    assert_eq!(finding.facts.name, "Fetch");
    assert_eq!(finding.facts.before.as_deref(), Some("value"));
    assert_eq!(finding.facts.after.as_deref(), Some("reference"));
}

#[test]
fn a_method_that_stops_returning_by_reference_is_breaking() {
    let mut old = fixture();
    sym(&mut old, FETCH).modifiers.push("ref".into());
    let new = fixture();
    let finding = only_one(&of("RETURN_REFERENCE_CHANGED", &old, &new)).clone();
    assert_eq!(finding.facts.code, Code::ReturnPassingChanged);
    assert_eq!(finding.facts.before.as_deref(), Some("reference"));
    assert_eq!(finding.facts.after.as_deref(), Some("value"));
}

#[test]
fn a_method_that_returns_by_reference_on_both_sides_is_not_reported() {
    let mut old = fixture();
    sym(&mut old, FETCH).modifiers.push("ref".into());
    let mut new = fixture();
    sym(&mut new, FETCH).modifiers.push("ref".into());
    assert!(of("RETURN_REFERENCE_CHANGED", &old, &new).is_empty());
}

#[test]
fn a_ref_struct_that_stops_being_ref_is_not_a_return_change() {
    let mut old = fixture();
    sym(&mut old, CLIENT).modifiers.push("ref".into());
    let new = fixture();
    assert!(of("RETURN_REFERENCE_CHANGED", &old, &new).is_empty());
}
