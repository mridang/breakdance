//! ATTRIBUTE_FINAL_ADDED: a class attribute gains `Final`.

use super::testing::{class, member, package, run};
use breakdance::languages::python::rules::attribute_final_added::*;
use breakdance::model::Kind;

/// The class `pkg.C` holding the attribute `pkg.C.a`, with the given modifier words.
fn with(modifiers: &[&str]) -> breakdance::model::Snapshot {
    let mut a = member("pkg.C.a", Kind::Field, "pkg.C");
    a.modifiers = modifiers.iter().map(|m| m.to_string()).collect();
    package(vec![class("pkg.C", "pkg"), a])
}

#[test]
fn a_class_attribute_that_gains_final_is_one_finding() {
    let findings = run(&AttributeFinalAdded, &with(&[]), &with(&["final"]));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "pkg.C.a");
    assert_eq!(
        findings[0].message,
        "The field a is now final. Code that extends or overrides it fails."
    );
}

#[test]
fn an_attribute_already_final_gives_no_finding() {
    let findings = run(&AttributeFinalAdded, &with(&["final"]), &with(&["final"]));
    assert!(findings.is_empty());
}
