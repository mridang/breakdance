//! Breaking-change rule tests for the .NET adapter.

use crate::common::builders::with_property;
use crate::common::rules::*;
use breakdance::ir::rule::Severity;
use breakdance::ir::taxonomy::Code;
use breakdance::model::{Signature, Supertype};

#[test]
fn changing_a_type_is_breaking() {
    let mut old = fixture();
    let mut new = fixture();
    sym(&mut old, FETCH).ty = Some(ty("int"));
    sym(&mut new, FETCH).ty = Some(ty("long"));
    let finding = only_one(&of("MEMBER_TYPE_CHANGED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Breaking);
    assert_eq!(
        finding.message,
        "The type of the method Fetch changed from int to long. Code that expects int fails."
    );
    assert_eq!(finding.facts.code, Code::TypeChanged);
    assert_eq!(finding.facts.name, "Fetch");
    assert_eq!(finding.facts.kind, "method");
    assert_eq!(finding.facts.before.as_deref(), Some("int"));
    assert_eq!(finding.facts.after.as_deref(), Some("long"));
}

#[test]
fn changing_a_return_type_is_breaking() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, FETCH).signature.as_mut().unwrap().returns = Some(ty("Demo.Lib.Other"));
    let finding = only_one(&of("RETURN_TYPE_CHANGED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Breaking);
    assert_eq!(finding.facts.code, Code::ReturnTypeChanged);
    assert_eq!(finding.facts.name, "Fetch");
    assert_eq!(finding.facts.before.as_deref(), Some("Demo.Lib.Response"));
    assert_eq!(finding.facts.after.as_deref(), Some("Demo.Lib.Other"));
}

#[test]
fn changing_base_types_is_review() {
    let old = fixture();
    let mut new = fixture();
    sym(&mut new, CLIENT).supertypes.push(Supertype {
        relation: "implements".into(),
        ty: ty(TRANSPORT),
    });
    let finding = only_one(&of("TYPE_SUPERTYPE_CHANGED", &old, &new)).clone();
    assert_eq!(finding.facts.code, Code::ParentAdded);
    assert_eq!(finding.facts.name, "Client");
    assert_eq!(finding.facts.after.as_deref(), Some(TRANSPORT));
}

#[test]
fn removing_a_base_type_is_parent_removed() {
    let mut old = fixture();
    sym(&mut old, CLIENT).supertypes.push(Supertype {
        relation: "implements".into(),
        ty: ty(TRANSPORT),
    });
    let new = fixture();
    let finding = only_one(&of("TYPE_SUPERTYPE_CHANGED", &old, &new)).clone();
    assert_eq!(finding.facts.code, Code::ParentRemoved);
    assert_eq!(finding.facts.name, "Client");
    assert_eq!(finding.facts.before.as_deref(), Some(TRANSPORT));
    assert!(
        finding
            .message
            .contains("Review code that uses it that way")
    );
    assert!(!finding.message.contains("fails"));
}

#[test]
fn changing_the_relation_of_a_base_type_is_parent_changed() {
    let mut old = fixture();
    sym(&mut old, CLIENT).supertypes.push(Supertype {
        relation: "extends".into(),
        ty: ty(TRANSPORT),
    });
    let mut new = fixture();
    sym(&mut new, CLIENT).supertypes.push(Supertype {
        relation: "implements".into(),
        ty: ty(TRANSPORT),
    });
    let finding = only_one(&of("TYPE_SUPERTYPE_CHANGED", &old, &new)).clone();
    assert_eq!(finding.facts.code, Code::ParentChanged);
    assert_eq!(
        finding.facts.before.as_deref(),
        Some(format!("extends {TRANSPORT}").as_str())
    );
    assert_eq!(
        finding.facts.after.as_deref(),
        Some(format!("implements {TRANSPORT}").as_str())
    );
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

#[test]
fn widening_a_write_only_property_type_is_not_reported() {
    let mut old = with_property(fixture(), serde_json::json!("public"));
    sym(&mut old, "Demo.Lib.Client#Name").ty = Some(ty("int"));
    let mut new = with_property(fixture(), serde_json::json!("public"));
    sym(&mut new, "Demo.Lib.Client#Name").ty = Some(ty("long"));
    assert!(of("MEMBER_TYPE_CHANGED", &old, &new).is_empty());
}

#[test]
fn widening_a_readable_property_type_is_breaking() {
    let mut old = with_property(fixture(), serde_json::json!("public"));
    sym(&mut old, "Demo.Lib.Client#Name").ty = Some(ty("int"));
    sym(&mut old, "Demo.Lib.Client#Name")
        .ext
        .insert("getter".into(), serde_json::json!("public"));
    let mut new = with_property(fixture(), serde_json::json!("public"));
    sym(&mut new, "Demo.Lib.Client#Name").ty = Some(ty("long"));
    sym(&mut new, "Demo.Lib.Client#Name")
        .ext
        .insert("getter".into(), serde_json::json!("public"));
    let finding = only_one(&of("MEMBER_TYPE_CHANGED", &old, &new)).clone();
    assert_eq!(finding.severity, Severity::Breaking);
    assert_eq!(finding.facts.before.as_deref(), Some("int"));
    assert_eq!(finding.facts.after.as_deref(), Some("long"));
}
