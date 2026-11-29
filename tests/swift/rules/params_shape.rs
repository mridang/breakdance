//! Breaking-change rule tests for the Swift adapter, one rule family per file.

use super::snapshots::*;

#[test]
fn removing_a_parameter_gives_one_finding() {
    let old = base();
    let mut new = base();
    sym(&mut new, "DemoLib.Client.init(transport:)")
        .signature
        .as_mut()
        .unwrap()
        .params
        .clear();
    let findings = run("PARAMETER_REMOVED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public DemoLib.Client.init(transport:) parameter transport was removed"
    );
}

#[test]
fn adding_a_required_parameter_gives_one_finding() {
    let old = base();
    let mut new = base();
    sym(&mut new, "DemoLib.Client.init(transport:)")
        .signature
        .as_mut()
        .unwrap()
        .params
        .push(param("retries", "Int", false));
    let findings = run("PARAMETER_ADDED_REQUIRED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public DemoLib.Client.init(transport:) gained required parameter retries"
    );
}
