//! Breaking-change rule tests for the .NET adapter.

use crate::common::rules::*;
use breakdance::ir::rule::Severity;
use breakdance::model::ParamKind;

#[test]
fn changing_a_parameter_type_is_review() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, CTOR).signature.as_mut().unwrap().params[0].ty = Some(ty("Demo.Lib.Other"));
    let finding = only_one(&of("PARAMETER_TYPE_CHANGED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Review);
    assert_eq!(
        finding.message,
        "Constructor Demo.Lib.Client#.ctor(Demo.Lib.ITransport) changed the type of parameter \
        transport from Demo.Lib.ITransport to Demo.Lib.Other"
    );
}

#[test]
fn removing_a_parameter_is_review() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, CTOR)
        .signature
        .as_mut()
        .unwrap()
        .params
        .clear();
    let finding = only_one(&of("PARAMETER_DECLARATION_REMOVED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Review);
    assert_eq!(
        finding.message,
        "Constructor Demo.Lib.Client#.ctor(Demo.Lib.ITransport) removed parameter transport"
    );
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
    assert_eq!(of("PARAMETER_DEFAULT_CHANGED", &old, &new).len(), 1);
    assert!(of("PARAMETER_DEFAULT_CHANGED", &old, &old).is_empty());
}

#[test]
fn an_optional_parameter_that_becomes_required_is_became_required() {
    let mut old = fixture();
    let p = &mut sym(&mut old, CTOR).signature.as_mut().unwrap().params[0];
    p.optional = true;
    let new = fixture();
    assert_eq!(of("PARAMETER_REQUIRED_CHANGED", &old, &new).len(), 1);
    assert!(of("PARAMETER_REQUIRED_CHANGED", &new, &old).is_empty());
}

#[test]
fn a_parameter_that_becomes_variadic_is_kind_changed_and_by_ref_is_by_reference_changed() {
    let old = fixture();
    let mut variadic = fixture();
    sym(&mut variadic, CTOR).signature.as_mut().unwrap().params[0].kind = ParamKind::Variadic;
    assert_eq!(of("PARAMETER_KIND_CHANGED", &old, &variadic).len(), 1);
    assert!(of("PARAMETER_REFERENCE_CHANGED", &old, &variadic).is_empty());

    let mut by_ref = fixture();
    sym(&mut by_ref, CTOR).signature.as_mut().unwrap().params[0].kind = ParamKind::ByRef;
    assert_eq!(of("PARAMETER_REFERENCE_CHANGED", &old, &by_ref).len(), 1);
    assert!(of("PARAMETER_KIND_CHANGED", &old, &by_ref).is_empty());
}
