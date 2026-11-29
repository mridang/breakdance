//! Breaking-change rule tests for the Swift adapter, one rule family per file.

use super::snapshots::*;

#[test]
fn an_enum_case_with_a_new_raw_value_gives_one_finding() {
    let (mut old, mut new) = with_enum(true);
    sym(&mut old, "DemoLib.Level.mid").value = Some("1".into());
    sym(&mut new, "DemoLib.Level.mid").value = Some("2".into());
    let findings = run("CONSTANT_VALUE_CHANGED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public DemoLib.Level.mid changed its raw value from 1 to 2"
    );
}
