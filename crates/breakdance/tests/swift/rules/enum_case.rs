//! The enum case rule: a public enum gains a case that the old snapshot did not have.

use super::snapshots::*;
use breakdance::ir::taxonomy::Code;
use breakdance::model::Kind;

const SLOW: &str = "DemoLib.Mode.slow";

#[test]
fn a_new_case_on_a_public_enum_gives_one_finding_naming_the_enum() {
    let old = with_enum_case();
    let new = add(
        with_enum_case(),
        "DemoLib.Response.status",
        SLOW,
        "slow",
        Kind::EnumCase,
        Some(MODE),
    );
    let finding = only(run("ENUM_CASE_ADDED", &old, &new));
    assert_eq!(finding.facts.code, Code::MemberAdded);
    assert_eq!(finding.facts.kind, "enum_case");
    assert_eq!(finding.facts.name, "slow");
    assert_eq!(finding.facts.owner.as_deref(), Some(MODE));
    assert_eq!(finding.facts.namespace.as_deref(), Some("DemoLib"));
}
