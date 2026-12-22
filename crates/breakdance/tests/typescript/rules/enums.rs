//! TypeScript rule tests: enums.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use breakdance::languages::typescript::rules::*;
use breakdance::model::Kind;

fn region(members: &[&str]) -> breakdance::model::Snapshot {
    let mut symbols = vec![member(None, "Region", Kind::Enum)];
    symbols.extend(
        members
            .iter()
            .map(|m| member(Some("Region"), m, Kind::EnumCase)),
    );
    snapshot(symbols)
}

#[test]
fn a_member_added_to_an_enum_reports_the_member() {
    let findings = run(
        &EnumMemberAdded,
        &region(&["Eu", "Us"]),
        &region(&["Eu", "Us", "Ap"]),
    );
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "ENUM_MEMBER_ADDED");
    assert_eq!(findings[0].severity, breakdance::ir::rule::Severity::Review);
    assert_eq!(findings[0].facts.code, Code::MemberAdded);
    assert_eq!(findings[0].facts.name, "Ap");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("Region"));
}

#[test]
fn an_enum_without_a_new_member_reports_nothing() {
    let findings = run(&EnumMemberAdded, &region(&["Eu"]), &region(&["Eu"]));
    assert!(findings.is_empty());
}

fn region_const(is_const: bool) -> breakdance::model::Snapshot {
    let mut region = member(None, "Region", Kind::Enum);
    if is_const {
        region.modifiers.push("const".into());
    }
    snapshot(vec![region])
}

#[test]
fn an_enum_made_const_is_breaking() {
    let findings = run(&EnumConstAdded, &region_const(false), &region_const(true));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "ENUM_CONST_ADDED");
    assert_eq!(findings[0].message, "The enum Region is now const.");
    assert!(run(&EnumConstRemoved, &region_const(false), &region_const(true)).is_empty());
}

#[test]
fn a_const_enum_made_regular_is_for_review() {
    let findings = run(&EnumConstRemoved, &region_const(true), &region_const(false));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "ENUM_CONST_REMOVED");
    assert_eq!(findings[0].severity, breakdance::ir::rule::Severity::Review);
    assert_eq!(findings[0].message, "The enum Region is no longer const.");
    assert!(run(&EnumConstAdded, &region_const(true), &region_const(false)).is_empty());
}

#[test]
fn an_enum_that_keeps_its_const_label_reports_nothing() {
    for is_const in [false, true] {
        let same = region_const(is_const);
        assert!(run(&EnumConstAdded, &same, &same).is_empty());
        assert!(run(&EnumConstRemoved, &same, &same).is_empty());
    }
}
