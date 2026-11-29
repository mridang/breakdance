//! Breaking-change rule tests for the Swift adapter, one rule family per file.

use super::snapshots::*;

#[test]
fn a_var_property_becoming_let_gives_one_finding() {
    let old = with_modifiers(base(), "DemoLib.Response.status", &[]);
    let new = base();
    let findings = run("PROPERTY_BECAME_READONLY", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public DemoLib.Response.status became read-only"
    );
}
