//! The conformance rule: a public type stops conforming to a supertype it had.

use super::snapshots::*;
use breakdance::ir::taxonomy::Code;
use breakdance::model::Supertype;

const CLIENT: &str = "DemoLib.Client";

#[test]
fn a_removed_conformance_gives_one_finding_naming_the_protocol() {
    let mut old = base();
    sym(&mut old, CLIENT).supertypes = vec![Supertype {
        relation: "conforms".into(),
        ty: ty("Swift.Sendable"),
    }];
    let finding = only(run("TYPE_SUPERTYPE_REMOVED", &old, &base()));
    assert_eq!(finding.facts.code, Code::ParentRemoved);
    assert_eq!(finding.facts.kind, "struct");
    assert_eq!(finding.facts.name, "Client");
    assert_eq!(finding.facts.before.as_deref(), Some("Swift.Sendable"));
}
