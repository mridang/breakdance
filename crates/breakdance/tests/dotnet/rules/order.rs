//! Breaking-change rule tests for the .NET adapter.

use crate::common::rules::*;
use breakdance::languages::dotnet::rules::rules;

#[test]
fn identical_snapshots_give_no_findings() {
    let snap = fixture();
    assert!(run(&snap, &snap).is_empty());
}

#[test]
fn rules_run_in_the_documented_order() {
    let ids: Vec<&str> = rules().iter().map(|r| r.id()).collect();
    assert_eq!(
        ids,
        [
            "OBJECT_DECLARATION_REMOVED",
            "OBJECT_PROTECTED_REMOVED",
            "OBJECT_VISIBILITY_NARROWED",
            "OBJECT_KIND_CHANGED",
            "PARAMETER_REQUIRED_ADDED",
            "OBJECT_SEALED_ADDED",
            "OBJECT_ABSTRACT_ADDED",
            "MEMBER_VIRTUAL_REMOVED",
            "MEMBER_STATIC_CHANGED",
            "INTERFACE_MEMBER_ADDED",
            "PROPERTY_SETTER_REMOVED",
            "GENERIC_CONSTRAINT_ADDED",
            "MEMBER_TYPE_CHANGED",
            "RETURN_TYPE_CHANGED",
            "PARAMETER_TYPE_CHANGED",
            "PARAMETER_DECLARATION_REMOVED",
            "TYPE_SUPERTYPE_CHANGED",
            "GENERIC_PARAMETERS_CHANGED",
            "MEMBER_READONLY_ADDED",
            "CONSTANT_VALUE_CHANGED",
            "PARAMETER_DEFAULT_CHANGED",
            "PARAMETER_REQUIRED_CHANGED",
            "PARAMETER_KIND_CHANGED",
            "PARAMETER_REFERENCE_CHANGED",
            "RETURN_REFERENCE_CHANGED",
        ]
    );
}
