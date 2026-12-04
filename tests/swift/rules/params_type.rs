//! Breaking-change rule tests for the Swift adapter, one rule family per file.

use super::snapshots::*;

#[test]
fn changing_a_parameter_type_gives_one_finding() {
    let mut old = base();
    sym(&mut old, "DemoLib.Client.init(transport:)")
        .signature
        .as_mut()
        .unwrap()
        .params = vec![param("transport", "Transport", false)];
    let mut new = old.clone();
    sym(&mut new, "DemoLib.Client.init(transport:)")
        .signature
        .as_mut()
        .unwrap()
        .params = vec![param("transport", "Other", false)];
    let findings = run("PARAMETER_CHANGED_TYPE", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public DemoLib.Client.init(transport:) parameter transport changed type from Transport to \
        Other"
    );
}

#[test]
fn a_defaulted_parameter_that_becomes_required_gives_one_finding() {
    let mut old = base();
    sym(&mut old, "DemoLib.Client.init(transport:)")
        .signature
        .as_mut()
        .unwrap()
        .params = vec![param("transport", "Transport", true)];
    let mut new = old.clone();
    sym(&mut new, "DemoLib.Client.init(transport:)")
        .signature
        .as_mut()
        .unwrap()
        .params = vec![param("transport", "Transport", false)];
    let findings = run("PARAMETER_CHANGED_REQUIRED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public DemoLib.Client.init(transport:) parameter transport became required"
    );
}
