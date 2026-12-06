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
        "enum member pkg.Color.RED changed value: 1 -> 2"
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
