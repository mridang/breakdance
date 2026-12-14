//! The read-only rule: a public property gains `let`, so writes to it stop compiling.

use super::snapshots::*;
use breakdance::ir::taxonomy::Code;

const STATUS: &str = "DemoLib.Response.status";

#[test]
fn a_property_that_becomes_read_only_gives_one_finding_with_the_modifier() {
    let old = with_modifiers(base(), STATUS, &[]);
    let finding = only(run("PROPERTY_READONLY_ADDED", &old, &base()));
    assert_eq!(finding.facts.code, Code::ModifierAdded);
    assert_eq!(finding.facts.modifier.as_deref(), Some("read-only"));
    assert_eq!(finding.facts.kind, "property");
    assert_eq!(finding.facts.name, "status");
    assert_eq!(finding.facts.owner.as_deref(), Some("DemoLib.Response"));
}
