//! Parameter label rules: a call-site label that is renamed, removed or added at a position.

use super::snapshots::*;

const INIT: &str = "DemoLib.Client.init(transport:)";

#[test]
fn a_label_removed_to_underscore_gives_one_finding() {
    let old = base();
    let new = with_labels(base(), INIT, &["_"]);
    let findings = run("ARGUMENT_LABEL_CHANGED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public DemoLib.Client.init(transport:) parameter transport label changed from transport \
         to _"
    );
}

#[test]
fn an_unchanged_label_gives_no_finding() {
    let old = base();
    let new = base();
    assert!(run("ARGUMENT_LABEL_CHANGED", &old, &new).is_empty());
}

#[test]
fn a_required_parameter_that_gains_a_label_gives_one_finding() {
    let old = with_labels(base(), INIT, &["_"]);
    let new = base();
    assert_eq!(run("ARGUMENT_LABEL_CHANGED", &old, &new).len(), 1);
}

#[test]
fn an_optional_parameter_inserted_before_a_label_gives_no_finding() {
    let old = base();
    let mut new = with_labels(base(), INIT, &["retries", "transport"]);
    sym(&mut new, INIT)
        .signature
        .as_mut()
        .unwrap()
        .params
        .insert(0, param("retries", "Int", true));
    assert!(run("ARGUMENT_LABEL_CHANGED", &old, &new).is_empty());
}

#[test]
fn a_label_that_is_missing_from_a_snapshot_gives_no_finding() {
    let mut old = base();
    sym(&mut old, INIT).ext.remove("param_labels");
    let new = with_labels(base(), INIT, &["_"]);
    assert!(run("ARGUMENT_LABEL_CHANGED", &old, &new).is_empty());
}
