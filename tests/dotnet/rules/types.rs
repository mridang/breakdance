//! Breaking-change rule tests for the .NET adapter.

use crate::common::rules::*;
use breakdance::ir::rule::Severity;
use breakdance::model::{Signature, Supertype};

#[test]
fn changing_a_type_is_review() {
    let mut old = fixture();
    let mut new = fixture();
    sym(&mut old, FETCH).ty = Some(ty("int"));
    sym(&mut new, FETCH).ty = Some(ty("long"));
    let finding = only_one(&of("MEMBER_TYPE_CHANGED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Review);
    assert_eq!(
        finding.message,
        "Method Demo.Lib.Client#Fetch() changed type from int to long"
    );
}

#[test]
fn changing_a_return_type_is_review() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, FETCH).signature.as_mut().unwrap().returns = Some(ty("Demo.Lib.Other"));
    let finding = only_one(&of("RETURN_TYPE_CHANGED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Review);
}

#[test]
fn changing_base_types_is_review() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, CLIENT).supertypes.push(Supertype {
        relation: "implements".into(),
        ty: ty(TRANSPORT),
    });
    only_one(&of("TYPE_SUPERTYPE_CHANGED", &old, &new));
}

#[test]
fn a_signature_added_to_a_symbol_without_one_is_not_a_return_change() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, CLIENT).signature = Some(Signature {
        params: vec![],
        returns: Some(ty("Demo.Lib.Response")),
        throws: vec![],
    });
    assert!(of("RETURN_TYPE_CHANGED", &old, &new).is_empty());
}
