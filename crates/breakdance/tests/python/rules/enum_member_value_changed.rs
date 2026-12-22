//! ENUM_MEMBER_VALUE_CHANGED: a public enum member changes its literal value.

use super::testing::{class, member, package, run};
use breakdance::languages::python::rules::enum_member_value_changed::*;
use breakdance::model::Kind;

/// The enum `pkg.Color` with the member `pkg.Color.RED` holding `value`.
fn with(value: &str) -> breakdance::model::Snapshot {
    let mut red = member("pkg.Color.RED", Kind::EnumCase, "pkg.Color");
    red.value = Some(value.into());
    package(vec![class("pkg.Color", "pkg"), red])
}

#[test]
fn an_enum_member_with_a_different_number_is_one_finding() {
    let findings = run(&EnumMemberValueChanged, &with("1"), &with("2"));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "pkg.Color.RED");
    assert_eq!(
        findings[0].message,
        "The value of the enum member RED changed from 1 to 2. Programs behave differently."
    );
}

#[test]
fn an_enum_member_with_the_same_number_written_another_way_gives_no_finding() {
    assert!(run(&EnumMemberValueChanged, &with("2"), &with("0x2")).is_empty());
}

#[test]
fn an_enum_member_whose_value_is_not_a_literal_gives_no_finding() {
    assert!(run(&EnumMemberValueChanged, &with("auto()"), &with("1")).is_empty());
}

#[test]
fn a_changed_enum_value_carries_the_old_and_new_value() {
    use breakdance::ir::taxonomy::Code;
    let findings = run(&EnumMemberValueChanged, &with("1"), &with("2"));
    assert_eq!(findings[0].facts.code, Code::ValueChanged);
    assert_eq!(findings[0].facts.before.as_deref(), Some("1"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("2"));
}
