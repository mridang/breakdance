//! Breaking-change rule tests for the .NET adapter.

use crate::common::builders::*;
use crate::common::rules::*;
use breakdance::ir::taxonomy::Code;
use serde_json::json;

#[test]
fn adding_an_abstract_member_to_an_interface_is_breaking() {
    let old = fixture();
    let mut new = fixture();
    let mut close = copy_of(&new, SEND);
    close.id = "Demo.Lib.ITransport#Close()".into();
    close.name = "Close".into();
    new.symbols.push(close);
    let finding = only_one(&of("INTERFACE_MEMBER_ADDED", &old, &new)).clone();
    assert_eq!(
        finding.message,
        "Demo.Lib.ITransport now requires the method Close. Every implementation must add it."
    );
    assert_eq!(finding.facts.code, Code::MemberRequirementAdded);
    assert_eq!(finding.facts.name, "Close");
    assert_eq!(finding.facts.kind, "method");
    assert_eq!(finding.facts.owner.as_deref(), Some(TRANSPORT));
}

#[test]
fn adding_a_static_member_to_an_interface_is_not_breaking() {
    let old = fixture();
    let mut new = fixture();
    let mut close = copy_of(&new, SEND);
    close.id = "Demo.Lib.ITransport#Close()".into();
    close.name = "Close".into();
    close.modifiers = vec!["static".into()];
    new.symbols.push(close);
    assert!(of("INTERFACE_MEMBER_ADDED", &old, &new).is_empty());
}

#[test]
fn removing_a_public_setter_is_breaking() {
    let old = with_property(fixture(), json!("public"));
    let new = with_property(fixture(), json!(null));
    let finding = only_one(&of("PROPERTY_SETTER_REMOVED", &old, &new)).clone();
    assert_eq!(
        finding.message,
        "The property Name is now read-only. Code that writes to it fails."
    );
    assert_eq!(finding.facts.code, Code::ModifierAdded);
    assert_eq!(finding.facts.modifier.as_deref(), Some("read-only"));
    assert_eq!(finding.facts.name, "Name");
    assert_eq!(finding.facts.kind, "property");
    assert_eq!(finding.facts.owner.as_deref(), Some(CLIENT));
}

#[test]
fn a_private_setter_going_away_is_not_breaking() {
    let old = with_property(fixture(), json!("private"));
    let new = with_property(fixture(), json!(null));
    assert!(of("PROPERTY_SETTER_REMOVED", &old, &new).is_empty());
}
