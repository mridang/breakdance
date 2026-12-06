//! Breaking-change rule tests for the .NET adapter.

use crate::common::rules::*;
use breakdance::ir::rule::Severity;

#[test]
fn sealing_a_public_class_is_breaking() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, CLIENT).modifiers.push("sealed".into());
    let finding = only_one(&of("OBJECT_SEALED_ADDED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Breaking);
    assert_eq!(finding.message, "Class Demo.Lib.Client became sealed");
}

#[test]
fn making_a_method_abstract_is_breaking() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, FETCH).modifiers.push("abstract".into());
    only_one(&of("OBJECT_ABSTRACT_ADDED", &old, &new));
}

#[test]
fn removing_virtual_is_breaking() {
    let mut old = fixture();
    sym(&mut old, FETCH).modifiers.push("virtual".into());
    let new = fixture();
    only_one(&of("MEMBER_VIRTUAL_REMOVED", &old, &new));
}

#[test]
fn becoming_static_is_breaking() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, FETCH).modifiers.push("static".into());
    only_one(&of("MEMBER_STATIC_CHANGED", &old, &new));
}

#[test]
fn a_method_that_starts_returning_by_reference_is_breaking() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, FETCH).modifiers.push("ref".into());
    let finding = only_one(&of("RETURN_REFERENCE_CHANGED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Breaking);
}

#[test]
fn a_method_that_stops_returning_by_reference_is_breaking() {
    let mut old = fixture();
    sym(&mut old, FETCH).modifiers.push("ref".into());
    let new = fixture();
    only_one(&of("RETURN_REFERENCE_CHANGED", &old, &new));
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
