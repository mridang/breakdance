//! Breaking-change rule tests for the Swift adapter, one rule family per file.

use super::snapshots::*;
use super_ast::ir::rule::Severity;
use super_ast::model::*;

fn with_type_param(mut snap: Snapshot, id: &str, bounds: &[&str]) -> Snapshot {
    sym(&mut snap, id).type_params = vec![TypeParam {
        name: "T".into(),
        bounds: bounds.iter().map(|b| ty(b)).collect(),
        variance: None,
        default: None,
    }];
    snap
}

#[test]
fn a_type_parameter_gaining_a_bound_gives_one_finding() {
    let old = with_type_param(base(), "DemoLib.Client", &[]);
    let new = with_type_param(base(), "DemoLib.Client", &["Equatable"]);
    let findings = run("TYPE_PARAMETER_CONSTRAINT_ADDED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].severity, Severity::Breaking);
    assert_eq!(
        findings[0].message,
        "public Struct DemoLib.Client type parameter T gained constraint Equatable"
    );
}

#[test]
fn a_type_parameter_with_an_unchanged_bound_gives_no_finding() {
    let old = with_type_param(base(), "DemoLib.Client", &["Equatable"]);
    let new = with_type_param(base(), "DemoLib.Client", &["Equatable"]);
    assert!(run("TYPE_PARAMETER_CONSTRAINT_ADDED", &old, &new).is_empty());
}
