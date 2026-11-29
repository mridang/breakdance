//! Breaking-change rule tests for the Swift adapter, one rule family per file.

use super::snapshots::*;

#[test]
fn an_open_method_becoming_public_gives_one_finding() {
    let old = with_modifiers(base(), "DemoLib.Client.fetch()", &["open"]);
    let new = base();
    let findings = run("OBJECT_VISIBILITY_NARROWED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public Method DemoLib.Client.fetch() narrowed from open to public"
    );
}
