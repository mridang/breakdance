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
        &EnumCaseAdded,
        &region(&["Eu", "Us"]),
        &region(&["Eu", "Us", "Ap"]),
    );
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "ENUM_CASE_ADDED");
    assert_eq!(findings[0].facts.code, Code::MemberAdded);
    assert_eq!(findings[0].facts.name, "Ap");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("Region"));
}

#[test]
fn an_enum_without_a_new_member_reports_nothing() {
    let findings = run(&EnumCaseAdded, &region(&["Eu"]), &region(&["Eu"]));
    assert!(findings.is_empty());
}
