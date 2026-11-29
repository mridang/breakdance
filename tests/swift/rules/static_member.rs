//! Breaking-change rule tests for the Swift adapter, one rule family per file.

use super::snapshots::*;

#[test]
fn member_became_static_reports_the_method() {
    let old = base();
    let new = with_modifiers(old.clone(), "DemoLib.Client.fetch()", &["static"]);
    let findings = run("MEMBER_BECAME_STATIC", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public DemoLib.Client.fetch() became static"
    );
}

#[test]
fn member_became_instance_reports_the_static_method_that_lost_static() {
    let old = with_modifiers(base(), "DemoLib.Client.fetch()", &["static"]);
    let new = base();
    let findings = run("MEMBER_BECAME_INSTANCE", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public DemoLib.Client.fetch() became an instance member"
    );
}
