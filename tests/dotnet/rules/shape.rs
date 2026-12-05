//! Breaking-change rule tests for the .NET adapter.

use crate::common::rules::*;
use super_ast::ir::rule::Severity;
use super_ast::model::Visibility as ModelVisibility;

#[test]
fn narrowing_a_public_method_to_internal_is_visibility_narrowed() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, FETCH).visibility = ModelVisibility::Internal;
    let finding = only_one(&of("OBJECT_VISIBILITY_NARROWED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Breaking);
    assert_eq!(
        finding.message,
        "Method Demo.Lib.Client#Fetch() was narrowed to internal"
    );
}

#[test]
fn changing_a_class_to_an_interface_is_kind_changed() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, CLIENT).kind = super_ast::model::Kind::Interface;
    let finding = only_one(&of("OBJECT_KIND_CHANGED", &old, &new)).clone();
    assert_eq!(
        finding.message,
        "Class Demo.Lib.Client changed kind to Interface"
    );
}

#[test]
fn narrowing_a_protected_method_to_internal_is_visibility_narrowed() {
    let mut old = fixture();
    sym(&mut old, FETCH).visibility = ModelVisibility::Protected;
    let mut new = fixture();
    sym(&mut new, FETCH).visibility = ModelVisibility::Internal;
    let finding = only_one(&of("OBJECT_VISIBILITY_NARROWED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Breaking);
}

#[test]
fn narrowing_a_protected_method_to_private_is_visibility_narrowed() {
    let mut old = fixture();
    sym(&mut old, FETCH).visibility = ModelVisibility::Protected;
    let mut new = fixture();
    sym(&mut new, FETCH).visibility = ModelVisibility::Private;
    only_one(&of("OBJECT_VISIBILITY_NARROWED", &old, &new));
}
