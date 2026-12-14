//! CLASS_FINAL_ADDED and METHOD_FINAL_ADDED: a class or a method gains `@final`.

use super::testing::{class, member, package, run};
use breakdance::languages::python::rules::class_final_added::*;
use breakdance::languages::python::rules::method_final_added::*;
use breakdance::model::{Kind, Snapshot};

/// The class `pkg.C` with the given modifier words, holding the method `pkg.C.m`, which takes
/// `method_modifiers`.
fn with(class_modifiers: &[&str], method_modifiers: &[&str]) -> Snapshot {
    let mut c = class("pkg.C", "pkg");
    c.modifiers = class_modifiers.iter().map(|m| m.to_string()).collect();
    let mut m = member("pkg.C.m", Kind::Method, "pkg.C");
    m.modifiers = method_modifiers.iter().map(|m| m.to_string()).collect();
    package(vec![c, m])
}

#[test]
fn a_class_that_gains_final_is_one_finding() {
    let findings = run(&ClassFinalAdded, &with(&[], &[]), &with(&["final"], &[]));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "pkg.C");
    assert_eq!(
        findings[0].message,
        "The class C is now final. Code that extends or overrides it fails."
    );
}

#[test]
fn a_class_already_final_gives_no_finding() {
    let findings = run(
        &ClassFinalAdded,
        &with(&["final"], &[]),
        &with(&["final"], &[]),
    );
    assert!(findings.is_empty());
}

#[test]
fn a_method_that_gains_final_is_one_finding() {
    let findings = run(&MethodFinalAdded, &with(&[], &[]), &with(&[], &["final"]));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "pkg.C.m");
    assert_eq!(
        findings[0].message,
        "The method m is now final. Code that extends or overrides it fails."
    );
}

#[test]
fn a_method_already_final_gives_no_finding() {
    let findings = run(
        &MethodFinalAdded,
        &with(&[], &["final"]),
        &with(&[], &["final"]),
    );
    assert!(findings.is_empty());
}

#[test]
fn final_findings_name_the_final_modifier() {
    use breakdance::ir::taxonomy::Code;
    let class_findings = run(&ClassFinalAdded, &with(&[], &[]), &with(&["final"], &[]));
    assert_eq!(class_findings[0].facts.code, Code::ModifierAdded);
    assert_eq!(class_findings[0].facts.modifier.as_deref(), Some("final"));
    let method_findings = run(&MethodFinalAdded, &with(&[], &[]), &with(&[], &["final"]));
    assert_eq!(method_findings[0].facts.code, Code::ModifierAdded);
    assert_eq!(method_findings[0].facts.modifier.as_deref(), Some("final"));
}
