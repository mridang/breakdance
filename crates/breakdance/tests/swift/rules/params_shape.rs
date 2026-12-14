//! Parameter label rules: a call-site label that is renamed, removed or added at a position.

use super::snapshots::*;
use breakdance::ir::taxonomy::Code;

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

#[test]
fn a_changed_label_gives_the_parameter_and_both_labels_with_namespace_and_package() {
    let finding = only(run(
        "ARGUMENT_LABEL_CHANGED",
        &base(),
        &with_labels(base(), INIT, &["_"]),
    ));
    assert_eq!(finding.facts.code, Code::ParameterRenamed);
    assert_eq!(finding.facts.kind, "constructor");
    assert_eq!(finding.facts.name, "init");
    assert_eq!(finding.facts.parameter.as_deref(), Some("transport"));
    assert_eq!(finding.facts.before.as_deref(), Some("transport"));
    assert_eq!(finding.facts.after.as_deref(), Some("_"));
    assert_eq!(finding.facts.namespace.as_deref(), Some("DemoLib"));
    assert_eq!(finding.facts.package.as_deref(), Some("DemoLib"));
}

#[test]
fn a_new_required_parameter_gives_one_finding_with_the_parameter() {
    let mut new = base();
    sym(&mut new, INIT)
        .signature
        .as_mut()
        .unwrap()
        .params
        .push(param("cache", "Int", false));
    let finding = only(run("PARAMETER_REQUIRED_ADDED", &base(), &new));
    assert_eq!(finding.facts.code, Code::ParameterAdded);
    assert_eq!(finding.facts.kind, "constructor");
    assert_eq!(finding.facts.name, "init");
    assert_eq!(finding.facts.parameter.as_deref(), Some("cache"));
}

#[test]
fn a_removed_parameter_gives_one_finding_with_the_parameter() {
    let mut new = base();
    sym(&mut new, INIT)
        .signature
        .as_mut()
        .unwrap()
        .params
        .clear();
    let finding = only(run("PARAMETER_DECLARATION_REMOVED", &base(), &new));
    assert_eq!(finding.facts.code, Code::ParameterRemoved);
    assert_eq!(finding.facts.kind, "constructor");
    assert_eq!(finding.facts.name, "init");
    assert_eq!(finding.facts.parameter.as_deref(), Some("transport"));
}

#[test]
fn an_optional_parameter_that_becomes_required_gives_one_finding_with_the_parameter() {
    let mut old = base();
    sym(&mut old, "DemoLib.Response.init(status:)")
        .signature
        .as_mut()
        .unwrap()
        .params[0]
        .optional = true;
    let finding = only(run("PARAMETER_REQUIRED_CHANGED", &old, &base()));
    assert_eq!(finding.facts.code, Code::ParameterMadeRequired);
    assert_eq!(finding.facts.kind, "constructor");
    assert_eq!(finding.facts.parameter.as_deref(), Some("status"));
}
