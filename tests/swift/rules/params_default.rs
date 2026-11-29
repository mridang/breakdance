//! Breaking-change rule tests for the Swift adapter, one rule family per file.

use super::snapshots::*;
use super_ast::model::*;

#[test]
fn a_changed_parameter_default_gives_one_finding() {
    let with_default = |default: &str| {
        let mut snap = base();
        sym(&mut snap, "DemoLib.Client.init(transport:)")
            .signature
            .as_mut()
            .unwrap()
            .params = vec![Param {
            default: Some(default.into()),
            optional: true,
            ..param("transport", "Transport", true)
        }];
        snap
    };
    let findings = run(
        "PARAMETER_CHANGED_DEFAULT",
        &with_default("a"),
        &with_default("b"),
    );
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public DemoLib.Client.init(transport:) parameter transport default changed from a to b"
    );
}
