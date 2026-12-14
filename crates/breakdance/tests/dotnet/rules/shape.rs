//! Breaking-change rule tests for the .NET adapter.

use crate::common::rules::*;
use breakdance::ir::rule::Severity;
use breakdance::ir::taxonomy::Code;
use breakdance::model::Visibility as ModelVisibility;

#[test]
fn narrowing_a_public_method_to_internal_is_visibility_narrowed() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, FETCH).visibility = ModelVisibility::Internal;
    let finding = only_one(&of("OBJECT_VISIBILITY_NARROWED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Breaking);
    assert_eq!(
        finding.message,
        "The method Fetch changed from public to internal. Some outside code can no longer use it as before."
    );
    assert_eq!(finding.facts.code, Code::AccessReduced);
    assert_eq!(finding.facts.name, "Fetch");
    assert_eq!(finding.facts.before.as_deref(), Some("public"));
    assert_eq!(finding.facts.after.as_deref(), Some("internal"));
}

#[test]
fn changing_a_class_to_an_interface_is_kind_changed() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, CLIENT).kind = breakdance::model::Kind::Interface;
    let finding = only_one(&of("OBJECT_KIND_CHANGED", &old, &new)).clone();
    assert_eq!(
        finding.message,
        "Client changed kind from Class to Interface. Code that relies on the old kind fails."
    );
    assert_eq!(finding.facts.code, Code::DeclarationKindChanged);
    assert_eq!(finding.facts.name, "Client");
    assert_eq!(finding.facts.before.as_deref(), Some("Class"));
    assert_eq!(finding.facts.after.as_deref(), Some("Interface"));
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
