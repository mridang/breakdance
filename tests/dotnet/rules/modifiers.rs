//! Breaking-change rule tests for the .NET adapter.

use crate::common::rules::*;
use super_ast::ir::rule::Severity;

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
