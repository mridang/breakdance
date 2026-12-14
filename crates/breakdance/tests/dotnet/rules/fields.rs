//! Breaking-change rule tests for the .NET adapter.

use crate::common::builders::*;
use crate::common::rules::*;
use breakdance::ir::taxonomy::Code;

#[test]
fn a_field_that_becomes_readonly_is_readonly_added() {
    let old = with_field(&[], None);
    let new = with_field(&["readonly"], None);
    let finding = only_one(&of("MEMBER_READONLY_ADDED", &old, &new)).clone();
    assert_eq!(finding.symbol, format!("{CLIENT}#LIMIT"));
    assert_eq!(finding.facts.code, Code::ModifierAdded);
    assert_eq!(finding.facts.modifier.as_deref(), Some("read-only"));
    assert_eq!(finding.facts.kind, "field");
    assert_eq!(finding.facts.name, "LIMIT");
    assert_eq!(finding.facts.owner.as_deref(), Some(CLIENT));
    assert!(of("MEMBER_READONLY_ADDED", &new, &old).is_empty());
}

#[test]
fn a_const_whose_value_changes_is_constant_value_changed() {
    let old = with_field(&["const"], Some("1"));
    let new = with_field(&["const"], Some("2"));
    let finding = only_one(&of("CONSTANT_VALUE_CHANGED", &old, &new)).clone();
    assert_eq!(finding.facts.code, Code::ValueChanged);
    assert_eq!(finding.facts.name, "LIMIT");
    assert_eq!(finding.facts.before.as_deref(), Some("1"));
    assert_eq!(finding.facts.after.as_deref(), Some("2"));
    assert!(of("CONSTANT_VALUE_CHANGED", &old, &old).is_empty());
}
