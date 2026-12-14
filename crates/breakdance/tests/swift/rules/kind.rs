//! The kind rule: a public declaration changes what kind of declaration it is.

use super::snapshots::*;
use breakdance::ir::taxonomy::Code;
use breakdance::model::Kind;

const RESPONSE: &str = "DemoLib.Response";

#[test]
fn a_struct_that_becomes_a_class_gives_one_finding_with_both_kinds() {
    let old = base();
    let new = with_kind(base(), RESPONSE, Kind::Class);
    let finding = only(run("OBJECT_KIND_CHANGED", &old, &new));
    assert_eq!(finding.facts.code, Code::DeclarationKindChanged);
    assert_eq!(finding.facts.name, "Response");
    assert_eq!(finding.facts.before.as_deref(), Some("Struct"));
    assert_eq!(finding.facts.after.as_deref(), Some("Class"));
}
