//! Breaking-change rule tests for the Swift adapter, one rule family per file.

use super::snapshots::*;

#[test]
fn changing_a_property_type_gives_one_type_change() {
    let old = base();
    let mut new = old.clone();
    sym(&mut new, "DemoLib.Response.status").ty = Some(ty("String"));
    let findings = run("TYPE_CHANGED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "DemoLib.Response.status");
    assert_eq!(
        findings[0].message,
        "public DemoLib.Response.status changed its type from Int to String"
    );
}

#[test]
fn changing_a_return_type_gives_one_finding() {
    let mut old = base();
    sym(&mut old, "DemoLib.Client.headers()")
        .signature
        .as_mut()
        .unwrap()
        .returns = Some(ty("[String]"));
    let mut new = old.clone();
    sym(&mut new, "DemoLib.Client.headers()")
        .signature
        .as_mut()
        .unwrap()
        .returns = Some(ty("String"));
    let findings = run("RETURN_CHANGED_TYPE", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public DemoLib.Client.headers() changed its return type from [String] to String"
    );
}

#[test]
fn a_return_type_that_disappears_gives_one_finding() {
    let mut old = base();
    sym(&mut old, "DemoLib.Client.headers()")
        .signature
        .as_mut()
        .unwrap()
        .returns = Some(ty("[String]"));
    let mut new = old.clone();
    sym(&mut new, "DemoLib.Client.headers()")
        .signature
        .as_mut()
        .unwrap()
        .returns = None;
    let findings = run("RETURN_CHANGED_TYPE", &old, &new);
    assert_eq!(findings.len(), 1);
    assert!(findings[0].message.ends_with("from [String] to (none)"));
}
