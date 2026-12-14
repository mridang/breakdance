//! Breakages of a public type's kind: changed kind, and gained abstract or final.

use super::builders::*;
use super::support::*;
use breakdance::ir::taxonomy::Code;
use breakdance::languages::java::rules::class_abstract_added::ClassAbstractAdded;
use breakdance::languages::java::rules::class_final_added::ClassFinalAdded;
use breakdance::languages::java::rules::class_kind_changed::ClassKindChanged;

#[test]
fn a_type_that_changes_kind_is_reported_once() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![sym("p.A", "interface", "public", None, &[])]);
    assert_eq!(reported(&run(&ClassKindChanged, &old, &new)), ["p.A"]);
}

#[test]
fn a_type_that_keeps_its_kind_is_not_reported_as_changed() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![class("p.A", "public", &["final"])]);
    assert!(run(&ClassKindChanged, &old, &new).is_empty());
}

#[test]
fn a_class_that_gains_abstract_is_reported() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![class("p.A", "public", &["abstract"])]);
    assert_eq!(reported(&run(&ClassAbstractAdded, &old, &new)), ["p.A"]);
}

#[test]
fn an_abstract_class_that_stays_abstract_is_not_reported() {
    let old = snapshot(vec![class("p.A", "public", &["abstract"])]);
    let new = snapshot(vec![class("p.A", "public", &["abstract"])]);
    assert!(run(&ClassAbstractAdded, &old, &new).is_empty());
}

#[test]
fn a_class_that_gains_final_is_reported() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![class("p.A", "public", &["final"])]);
    assert_eq!(reported(&run(&ClassFinalAdded, &old, &new)), ["p.A"]);
}

#[test]
fn a_type_that_changes_kind_reports_the_old_and_new_kind() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![sym("p.A", "interface", "public", None, &[])]);
    let found = run(&ClassKindChanged, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::DeclarationKindChanged);
    assert_eq!(facts.name, "A");
    assert_eq!(facts.before.as_deref(), Some("class"));
    assert_eq!(facts.after.as_deref(), Some("interface"));
}

#[test]
fn a_class_that_gains_abstract_reports_the_modifier() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![class("p.A", "public", &["abstract"])]);
    let found = run(&ClassAbstractAdded, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::ModifierAdded);
    assert_eq!(facts.modifier.as_deref(), Some("abstract"));
    assert_eq!(facts.kind, "class");
    assert_eq!(facts.name, "A");
}

#[test]
fn a_class_that_gains_final_reports_the_modifier() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![class("p.A", "public", &["final"])]);
    let found = run(&ClassFinalAdded, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::ModifierAdded);
    assert_eq!(facts.modifier.as_deref(), Some("final"));
    assert_eq!(facts.name, "A");
}

#[test]
fn a_finding_carries_the_package_and_namespace_of_its_symbol() {
    let old = snapshot_in("com.acme", vec![class("com.acme.A", "public", &[])]);
    let new = snapshot_in(
        "com.acme",
        vec![class("com.acme.A", "public", &["abstract"])],
    );
    let found = run(&ClassAbstractAdded, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.package.as_deref(), Some("com.acme"));
    assert_eq!(facts.namespace.as_deref(), Some("com.acme"));
}
