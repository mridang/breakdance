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
        "The generic parameters of the class Response changed from T to T: Demo.Lib.ITransport. Code that uses the old form fails."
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
fn adding_a_type_parameter_is_breaking() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, RESPONSE).type_params.push(TypeParam {
        name: "T".into(),
        bounds: vec![],
        variance: None,
        default: None,
    });
    let finding = only_one(&of("GENERIC_PARAMETERS_CHANGED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Breaking);
    assert_eq!(finding.facts.code, Code::TypeGenericsChanged);
    assert_eq!(finding.facts.name, "Response");
    assert_eq!(finding.facts.before.as_deref(), Some("(none)"));
    assert_eq!(finding.facts.after.as_deref(), Some("T"));
}

#[test]
fn renaming_a_type_parameter_with_the_same_constraints_is_not_reported() {
    let mut old = fixture();
    let mut new = fixture();
    let bound = ty(TRANSPORT);
    sym(&mut old, RESPONSE).type_params.push(TypeParam {
        name: "T".into(),
        bounds: vec![bound.clone()],
        variance: None,
        default: None,
    });
    sym(&mut new, RESPONSE).type_params.push(TypeParam {
        name: "U".into(),
        bounds: vec![bound],
        variance: None,
        default: None,
    });
    assert!(of("GENERIC_PARAMETERS_CHANGED", &old, &new).is_empty());
}

#[test]
fn reordering_type_parameters_is_breaking() {
    let param = |name: &str| TypeParam {
        name: name.into(),
        bounds: vec![],
        variance: None,
        default: None,
    };
    let mut old = fixture();
    let mut new = fixture();
    sym(&mut old, RESPONSE).type_params = vec![param("T"), param("U")];
    sym(&mut new, RESPONSE).type_params = vec![param("U"), param("T")];
    let finding = only_one(&of("GENERIC_PARAMETERS_CHANGED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Breaking);
    assert_eq!(finding.facts.before.as_deref(), Some("T, U"));
    assert_eq!(finding.facts.after.as_deref(), Some("U, T"));
}

#[test]
fn a_constraint_only_change_shows_the_bound_on_the_new_side_only() {
    let param = |bounds: Vec<_>| TypeParam {
        name: "T".into(),
        bounds,
        variance: None,
        default: None,
    };
    let mut old = fixture();
    let mut new = fixture();
    sym(&mut old, RESPONSE).type_params = vec![param(vec![])];
    sym(&mut new, RESPONSE).type_params = vec![param(vec![ty(TRANSPORT)])];
    let finding = only_one(&of("GENERIC_PARAMETERS_CHANGED", &old, &new)).clone();
    assert_eq!(finding.facts.before.as_deref(), Some("T"));
    assert_eq!(
        finding.facts.after.as_deref(),
        Some("T: Demo.Lib.ITransport")
    );
}
