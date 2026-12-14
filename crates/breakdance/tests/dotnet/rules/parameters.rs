//! Breaking-change rule tests for the .NET adapter.

use crate::common::rules::*;
use breakdance::ir::rule::Severity;
use breakdance::ir::taxonomy::Code;

#[test]
fn adding_a_required_parameter_is_breaking() {
    let old = fixture();
    let mut new = fixture();
    let mut extra = sym(&mut new, CTOR).signature.clone().unwrap().params[0].clone();
    extra.name = "extra".into();
    extra.optional = false;
    sym(&mut new, CTOR)
        .signature
        .as_mut()
        .unwrap()
        .params
        .push(extra);
    let finding = only_one(&of("PARAMETER_REQUIRED_ADDED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Breaking);
    assert_eq!(
        finding.message,
        "The constructor Client has a new parameter extra. Calls written for the old signature can fail."
    );
    assert_eq!(finding.facts.code, Code::ParameterAdded);
    assert_eq!(finding.facts.parameter.as_deref(), Some("extra"));
}

#[test]
fn adding_an_optional_parameter_is_not_breaking() {
    let old = fixture();
    let mut new = fixture();
    let mut extra = sym(&mut new, CTOR).signature.clone().unwrap().params[0].clone();
    extra.name = "extra".into();
    extra.optional = true;
    sym(&mut new, CTOR)
        .signature
        .as_mut()
        .unwrap()
        .params
        .push(extra);
    assert!(of("PARAMETER_REQUIRED_ADDED", &old, &new).is_empty());
}

#[test]
fn adding_an_optional_parameter_to_a_method_removes_no_overload() {
    let old = fixture();
    let mut new = without(&old, CTOR);
    let mut ctor = copy_of(&old, CTOR);
    ctor.id = "Demo.Lib.Client#.ctor(Demo.Lib.ITransport,System.Boolean)".into();
    let mut extra = ctor.signature.clone().unwrap().params[0].clone();
    extra.name = "retry".into();
    extra.optional = true;
    ctor.signature.as_mut().unwrap().params.push(extra);
    new.symbols.push(ctor);
    assert!(of("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty());
}

#[test]
fn adding_a_required_parameter_to_a_method_removes_the_old_overload() {
    let old = fixture();
    let mut new = without(&old, CTOR);
    let mut ctor = copy_of(&old, CTOR);
    ctor.id = "Demo.Lib.Client#.ctor(Demo.Lib.ITransport,System.Boolean)".into();
    let mut extra = ctor.signature.clone().unwrap().params[0].clone();
    extra.name = "retry".into();
    extra.optional = false;
    ctor.signature.as_mut().unwrap().params.push(extra);
    new.symbols.push(ctor);
    assert_eq!(of("OBJECT_DECLARATION_REMOVED", &old, &new).len(), 1);
}
