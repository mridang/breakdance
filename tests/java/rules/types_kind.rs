//! Breakages of a public type's kind: changed kind, and gained abstract or final.

use super::builders::*;
use super::support::*;
use super_ast::languages::java::rules::class_now_abstract::ClassNowAbstract;
use super_ast::languages::java::rules::class_now_final::ClassNowFinal;
use super_ast::languages::java::rules::class_type_changed::ClassTypeChanged;

#[test]
fn a_type_that_changes_kind_is_reported_once() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![sym("p.A", "interface", "public", None, &[])]);
    assert_eq!(reported(&run(&ClassTypeChanged, &old, &new)), ["p.A"]);
}

#[test]
fn a_type_that_keeps_its_kind_is_not_reported_as_changed() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![class("p.A", "public", &["final"])]);
    assert!(run(&ClassTypeChanged, &old, &new).is_empty());
}

#[test]
fn a_class_that_gains_abstract_is_reported() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![class("p.A", "public", &["abstract"])]);
    assert_eq!(reported(&run(&ClassNowAbstract, &old, &new)), ["p.A"]);
}

#[test]
fn an_abstract_class_that_stays_abstract_is_not_reported() {
    let old = snapshot(vec![class("p.A", "public", &["abstract"])]);
    let new = snapshot(vec![class("p.A", "public", &["abstract"])]);
    assert!(run(&ClassNowAbstract, &old, &new).is_empty());
}

#[test]
fn a_class_that_gains_final_is_reported() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![class("p.A", "public", &["final"])]);
    assert_eq!(reported(&run(&ClassNowFinal, &old, &new)), ["p.A"]);
}
