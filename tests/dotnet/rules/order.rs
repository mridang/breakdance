//! Breaking-change rule tests for the .NET adapter.

use crate::common::rules::*;
use super_ast::languages::dotnet::rules::rules;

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
            "OBJECT_REMOVED",
            "PROTECTED_OBJECT_REMOVED",
            "VISIBILITY_NARROWED",
            "KIND_CHANGED",
            "REQUIRED_PARAMETER_ADDED",
            "SEALED_ADDED",
            "ABSTRACT_ADDED",
            "VIRTUAL_REMOVED",
            "STATIC_CHANGED",
            "INTERFACE_MEMBER_ADDED",
            "SETTER_REMOVED",
            "TYPE_CONSTRAINT_ADDED",
            "TYPE_CHANGED",
            "RETURN_TYPE_CHANGED",
            "PARAMETER_TYPE_CHANGED",
            "PARAMETER_REMOVED",
            "SUPERTYPES_CHANGED",
            "TYPE_PARAMETERS_CHANGED",
            "READONLY_ADDED",
            "CONSTANT_VALUE_CHANGED",
            "PARAMETER_CHANGED_DEFAULT",
            "PARAMETER_BECAME_REQUIRED",
            "PARAMETER_KIND_CHANGED",
            "PARAMETER_BY_REFERENCE_CHANGED",
        ]
    );
}
