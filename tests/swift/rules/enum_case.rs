//! Breaking-change rule tests for the Swift adapter, one rule family per file.

use super::snapshots::*;

#[test]
fn adding_an_enum_case_gives_one_finding() {
    let (old, new) = with_enum(false);
    let findings = run("ENUM_CASE_ADDED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "DemoLib.Level.mid");
    assert_eq!(
        findings[0].message,
        "public EnumMember DemoLib.Level.mid was added as a new enum case"
    );
}

#[test]
fn an_existing_enum_case_gives_no_finding() {
    let (old, new) = with_enum(true);
    assert!(run("ENUM_CASE_ADDED", &old, &new).is_empty());
}
