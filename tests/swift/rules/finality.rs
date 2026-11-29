//! Breaking-change rule tests for the Swift adapter, one rule family per file.

use super::snapshots::*;
use super_ast::model::*;

#[test]
fn class_became_final_reports_the_class() {
    let mut old = base();
    sym(&mut old, "DemoLib.Client").kind = Kind::Class;
    let old = with_modifiers(old, "DemoLib.Client", &["open"]);
    let new = with_modifiers(old.clone(), "DemoLib.Client", &["final"]);
    let findings = run("CLASS_BECAME_FINAL", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].message, "public DemoLib.Client became final");
}

#[test]
fn a_public_class_that_is_not_open_becoming_final_gives_no_finding() {
    let mut old = base();
    sym(&mut old, "DemoLib.Client").kind = Kind::Class;
    let old = with_modifiers(old, "DemoLib.Client", &["public"]);
    let new = with_modifiers(old.clone(), "DemoLib.Client", &["public", "final"]);
    assert!(run("CLASS_BECAME_FINAL", &old, &new).is_empty());
}

#[test]
fn member_became_final_reports_the_method() {
    let old = with_modifiers(base(), "DemoLib.Client.fetch()", &["open"]);
    let new = with_modifiers(old.clone(), "DemoLib.Client.fetch()", &["final"]);
    let findings = run("MEMBER_BECAME_FINAL", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "public DemoLib.Client.fetch() became final"
    );
}

#[test]
fn a_public_method_that_is_not_open_becoming_final_gives_no_finding() {
    let old = with_modifiers(base(), "DemoLib.Client.fetch()", &["public"]);
    let new = with_modifiers(old.clone(), "DemoLib.Client.fetch()", &["public", "final"]);
    assert!(run("MEMBER_BECAME_FINAL", &old, &new).is_empty());
}
