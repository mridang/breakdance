//! Breaking-change rule tests for the .NET adapter.

use crate::common::rules::*;
use breakdance::ir::rule::Severity;
use breakdance::ir::taxonomy::Code;
use breakdance::model::Visibility as ModelVisibility;

#[test]
fn removing_a_public_method_gives_one_breaking_object_declaration_removed() {
    let old = fixture();
    let new = without(&old, FETCH);
    let finding = only_one(&of("OBJECT_DECLARATION_REMOVED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Breaking);
    assert_eq!(finding.facts.code, Code::DeclarationRemoved);
    assert_eq!(finding.facts.kind, "method");
    assert_eq!(finding.facts.name, "Fetch");
    assert_eq!(finding.facts.owner.as_deref(), Some(CLIENT));
    assert_eq!(finding.symbol, FETCH);
    assert_eq!(
        finding.message,
        "The method Fetch was removed. Code that uses it fails."
    );
}

#[test]
fn removing_hidden_or_internal_symbols_gives_no_object_declaration_removed() {
    let old = fixture();
    for id in [PLUMBING, WARM, CACHE] {
        let new = without(&old, id);
        assert!(
            of("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty(),
            "{id}"
        );
    }
}

#[test]
fn removing_a_protected_method_gives_object_protected_removed_only() {
    let mut old = fixture();
    sym(&mut old, FETCH).visibility = ModelVisibility::Protected;
    let new = without(&old, FETCH);
    let finding = only_one(&of("OBJECT_PROTECTED_REMOVED", &old, &new)).clone();
    assert_eq!(finding.facts.code, Code::DeclarationRemoved);
    assert_eq!(finding.facts.name, "Fetch");
    assert_eq!(
        finding.message,
        "The method Fetch was removed. Code that uses it fails."
    );
    assert!(of("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty());
}

#[test]
fn a_removed_symbol_records_the_assembly_and_its_namespace() {
    let old = fixture();
    let new = without(&old, CLIENT);
    let finding = only_one(&of("OBJECT_DECLARATION_REMOVED", &old, &new)).clone();
    assert_eq!(finding.facts.package.as_deref(), Some("Demo.Lib"));
    assert_eq!(finding.facts.namespace.as_deref(), Some("Demo.Lib"));
}

#[test]
fn a_removed_member_records_the_namespace_of_the_type_it_belongs_to() {
    let old = fixture();
    let new = without(&old, FETCH);
    let finding = only_one(&of("OBJECT_DECLARATION_REMOVED", &old, &new)).clone();
    assert_eq!(finding.facts.package.as_deref(), Some("Demo.Lib"));
    assert_eq!(finding.facts.namespace.as_deref(), Some("Demo.Lib"));
    assert_eq!(finding.facts.owner.as_deref(), Some(CLIENT));
}
