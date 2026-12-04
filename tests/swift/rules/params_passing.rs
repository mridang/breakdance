//! Breaking-change rule tests for the Swift adapter, one rule family per file.

use super::snapshots::*;
use super_ast::model::*;

#[test]
fn a_labelled_parameter_becoming_unlabelled_gives_one_finding() {
    let old = base();
    let mut new = base();
    sym(&mut new, "DemoLib.Client.init(transport:)")
        .signature
        .as_mut()
        .unwrap()
        .params[0]
        .kind = ParamKind::PositionalOnly;
    let findings = run("PARAMETER_CHANGED_KIND", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public DemoLib.Client.init(transport:) parameter transport changed kind from keyword_only \
        to positional_only"
    );
}

#[test]
fn a_parameter_becoming_inout_gives_one_finding() {
    let old = base();
    let mut new = base();
    sym(&mut new, "DemoLib.Client.init(transport:)")
        .signature
        .as_mut()
        .unwrap()
        .params[0]
        .kind = ParamKind::ByRef;
    let findings = run("PARAMETER_CHANGED_BY_REFERENCE", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public DemoLib.Client.init(transport:) parameter transport changed how it is passed"
    );
}
