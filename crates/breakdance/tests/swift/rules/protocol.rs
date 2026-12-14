//! The protocol rule: a public protocol gains a requirement, so every conformer must add it.

use super::snapshots::*;
use breakdance::ir::taxonomy::Code;
use breakdance::model::Kind;

const TRANSPORT: &str = "DemoLib.Transport";

#[test]
fn a_new_requirement_gives_one_finding_naming_the_protocol() {
    let old = base();
    let new = add(
        base(),
        "DemoLib.Transport.send(_:)",
        "DemoLib.Transport.close()",
        "close",
        Kind::Method,
        Some(TRANSPORT),
    );
    let finding = only(run("PROTOCOL_REQUIREMENT_ADDED", &old, &new));
    assert_eq!(finding.facts.code, Code::MemberRequirementAdded);
    assert_eq!(finding.facts.kind, "method");
    assert_eq!(finding.facts.name, "close");
    assert_eq!(finding.facts.owner.as_deref(), Some(TRANSPORT));
    assert_eq!(finding.facts.impact.as_str(), "implementers");
}
