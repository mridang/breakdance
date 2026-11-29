//! Breaking-change rule tests for the Swift adapter, one rule family per file.

use super::snapshots::*;
use super_ast::model::*;

#[test]
fn removing_a_conformance_gives_one_finding() {
    let mut old = base();
    sym(&mut old, "DemoLib.Response")
        .supertypes
        .push(Supertype {
            relation: "conforms".into(),
            ty: ty("Equatable"),
        });
    let new = base();
    let findings = run("CONFORMANCE_REMOVED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public DemoLib.Response removed conformance to Equatable"
    );
}
