//! Breaking-change rule tests for the .NET adapter.

use crate::common::rules::*;
use breakdance::ir::rule::Severity;
use breakdance::ir::taxonomy::Code;
use breakdance::model::TypeParam;

#[test]
fn adding_a_constraint_to_a_type_parameter_is_breaking() {
    let mut old = fixture();
    let mut new = fixture();
    let param = TypeParam {
        name: "T".into(),
        bounds: vec![],
        variance: None,
        default: None,
    };
    sym(&mut old, RESPONSE).type_params.push(param.clone());
    let mut constrained = param;
    constrained.bounds.push(ty(TRANSPORT));
    sym(&mut new, RESPONSE).type_params.push(constrained);
    let finding = only_one(&of("GENERIC_CONSTRAINT_ADDED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Breaking);
    assert_eq!(
        finding.message,
        "Class Demo.Lib.Response added a constraint to the type parameter T"
    );
    assert_eq!(finding.facts.code, Code::TypeGenericsChanged);
    assert_eq!(finding.facts.name, "Response");
    assert_eq!(finding.facts.kind, "class");
    assert_eq!(finding.facts.before.as_deref(), Some("T"));
    assert_eq!(
        finding.facts.after.as_deref(),
        Some("T: Demo.Lib.ITransport")
    );
}

#[test]
fn adding_a_type_parameter_is_review() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, RESPONSE).type_params.push(TypeParam {
        name: "T".into(),
        bounds: vec![],
        variance: None,
        default: None,
    });
    let finding = only_one(&of("GENERIC_PARAMETERS_CHANGED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Review);
    assert_eq!(finding.facts.code, Code::TypeGenericsChanged);
    assert_eq!(finding.facts.name, "Response");
    assert_eq!(finding.facts.before.as_deref(), Some("(none)"));
    assert_eq!(finding.facts.after.as_deref(), Some("T"));
}
