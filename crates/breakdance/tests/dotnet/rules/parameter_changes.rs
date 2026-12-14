//! Breaking-change rule tests for the .NET adapter.

use crate::common::rules::*;
use breakdance::ir::rule::Severity;
use breakdance::ir::taxonomy::Code;
use breakdance::model::ParamKind;

#[test]
fn changing_a_parameter_type_is_breaking() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, CTOR).signature.as_mut().unwrap().params[0].ty = Some(ty("Demo.Lib.Other"));
    let finding = only_one(&of("PARAMETER_TYPE_CHANGED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Breaking);
    assert_eq!(
        finding.message,
        "Constructor Demo.Lib.Client#.ctor(Demo.Lib.ITransport) changed the type of parameter \
        transport from Demo.Lib.ITransport to Demo.Lib.Other"
    );
    assert_eq!(finding.facts.code, Code::ParameterTypeChanged);
    assert_eq!(finding.facts.parameter.as_deref(), Some("transport"));
    assert_eq!(finding.facts.before.as_deref(), Some("Demo.Lib.ITransport"));
    assert_eq!(finding.facts.after.as_deref(), Some("Demo.Lib.Other"));
}

#[test]
fn removing_a_parameter_is_breaking() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, CTOR)
        .signature
        .as_mut()
        .unwrap()
        .params
        .clear();
    let finding = only_one(&of("PARAMETER_DECLARATION_REMOVED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Breaking);
    assert_eq!(
        finding.message,
        "Constructor Demo.Lib.Client#.ctor(Demo.Lib.ITransport) removed parameter transport"
    );
    assert_eq!(finding.facts.code, Code::ParameterRemoved);
    assert_eq!(finding.facts.parameter.as_deref(), Some("transport"));
}

#[test]
fn a_parameter_default_that_changes_is_changed_default() {
    let mut old = fixture();
    let mut new = fixture();
    for (snap, value) in [(&mut old, "1"), (&mut new, "2")] {
        let p = &mut sym(snap, CTOR).signature.as_mut().unwrap().params[0];
        p.optional = true;
        p.default = Some(value.into());
    }
    let finding = only_one(&of("PARAMETER_DEFAULT_CHANGED", &old, &new)).clone();
    assert_eq!(finding.facts.code, Code::DefaultChanged);
    assert_eq!(finding.facts.parameter.as_deref(), Some("transport"));
    assert_eq!(finding.facts.before.as_deref(), Some("1"));
    assert_eq!(finding.facts.after.as_deref(), Some("2"));
    assert!(of("PARAMETER_DEFAULT_CHANGED", &old, &old).is_empty());
}

#[test]
fn an_optional_parameter_that_becomes_required_is_became_required() {
    let mut old = fixture();
    let p = &mut sym(&mut old, CTOR).signature.as_mut().unwrap().params[0];
    p.optional = true;
    let new = fixture();
    let finding = only_one(&of("PARAMETER_REQUIRED_CHANGED", &old, &new)).clone();
    assert_eq!(finding.facts.code, Code::ParameterMadeRequired);
    assert_eq!(finding.facts.parameter.as_deref(), Some("transport"));
    assert!(of("PARAMETER_REQUIRED_CHANGED", &new, &old).is_empty());
}

#[test]
fn a_parameter_that_becomes_variadic_is_kind_changed_and_by_ref_is_by_reference_changed() {
    let old = fixture();
    let mut variadic = fixture();
    sym(&mut variadic, CTOR).signature.as_mut().unwrap().params[0].kind = ParamKind::Variadic;
    let finding = only_one(&of("PARAMETER_KIND_CHANGED", &old, &variadic)).clone();
    assert_eq!(finding.facts.code, Code::ParameterPassingChanged);
    assert_eq!(finding.facts.parameter.as_deref(), Some("transport"));
    assert_eq!(finding.facts.before.as_deref(), Some("by value"));
    assert_eq!(finding.facts.after.as_deref(), Some("params"));
    assert!(of("PARAMETER_REFERENCE_CHANGED", &old, &variadic).is_empty());

    let mut by_ref = fixture();
    sym(&mut by_ref, CTOR).signature.as_mut().unwrap().params[0].kind = ParamKind::ByRef;
    let finding = only_one(&of("PARAMETER_REFERENCE_CHANGED", &old, &by_ref)).clone();
    assert_eq!(finding.facts.code, Code::ParameterPassingChanged);
    assert_eq!(finding.facts.parameter.as_deref(), Some("transport"));
    assert_eq!(finding.facts.before.as_deref(), Some("by value"));
    assert_eq!(finding.facts.after.as_deref(), Some("by reference"));
    assert!(of("PARAMETER_KIND_CHANGED", &old, &by_ref).is_empty());
}

#[test]
fn widening_a_parameter_type_is_not_reported() {
    let mut old = fixture();
    let mut new = fixture();
    sym(&mut old, CTOR).signature.as_mut().unwrap().params[0].ty = Some(ty("int"));
    sym(&mut new, CTOR).signature.as_mut().unwrap().params[0].ty = Some(ty("long"));
    assert!(of("PARAMETER_TYPE_CHANGED", &old, &new).is_empty());
}

#[test]
fn narrowing_a_parameter_type_is_breaking() {
    let mut old = fixture();
    let mut new = fixture();
    sym(&mut old, CTOR).signature.as_mut().unwrap().params[0].ty = Some(ty("long"));
    sym(&mut new, CTOR).signature.as_mut().unwrap().params[0].ty = Some(ty("int"));
    let finding = only_one(&of("PARAMETER_TYPE_CHANGED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Breaking);
    assert_eq!(finding.facts.before.as_deref(), Some("long"));
    assert_eq!(finding.facts.after.as_deref(), Some("int"));
}

#[test]
fn widening_a_by_reference_parameter_type_is_breaking() {
    let mut old = fixture();
    let mut new = fixture();
    for (snap, text) in [(&mut old, "int"), (&mut new, "long")] {
        let param = &mut sym(snap, CTOR).signature.as_mut().unwrap().params[0];
        param.ty = Some(ty(text));
        param.kind = ParamKind::ByRef;
    }
    only_one(&of("PARAMETER_TYPE_CHANGED", &old, &new));
}
