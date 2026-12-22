//! Field and property rules: type changes, becoming final, and becoming a read-only property.

use super::*;
use breakdance::ir::rule::{Finding, Severity};
use breakdance::model::Kind;

#[test]
fn a_writable_field_whose_type_changes_is_changed_type_in_both_directions() {
    let field = |t: &str| snapshot(vec![class("C"), member("C", "v", Kind::Field, Some(t))]);
    let findings = run("FIELD_TYPE_CHANGED", &field("String"), &field("String?"));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::TypeChanged);
    assert_eq!(findings[0].facts.kind, "field");
    assert_eq!(findings[0].facts.name, "v");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("pkg.C"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("String"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("String?"));
    assert_eq!(
        run("FIELD_TYPE_CHANGED", &field("String?"), &field("String")).len(),
        1
    );
}

#[test]
fn a_getter_only_type_change_that_narrows_is_not_changed_type() {
    let prop = |t: &str| {
        snapshot(vec![
            class("C"),
            with_modifiers(member("C", "v", Kind::Property, Some(t)), &["get"]),
        ])
    };
    assert!(run("FIELD_TYPE_CHANGED", &prop("String?"), &prop("String")).is_empty());
    assert_eq!(
        run("FIELD_TYPE_CHANGED", &prop("String"), &prop("String?")).len(),
        1
    );
}

#[test]
fn a_field_that_gains_final_is_became_final() {
    let old = snapshot(vec![class("C"), member("C", "v", Kind::Field, Some("int"))]);
    let new = snapshot(vec![
        class("C"),
        with_modifiers(member("C", "v", Kind::Field, Some("int")), &["final"]),
    ]);
    let findings = run("FIELD_FINAL_ADDED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::ModifierAdded);
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("final"));
    assert_eq!(findings[0].facts.kind, "field");
    assert_eq!(findings[0].facts.name, "v");
}

#[test]
fn a_writable_field_that_becomes_a_read_only_property_is_breaking() {
    let old = snapshot(vec![
        class("C"),
        member("C", "v", Kind::Field, Some("String")),
    ]);
    let new = snapshot(vec![
        class("C"),
        with_modifiers(member("C", "v", Kind::Property, Some("String")), &["get"]),
    ]);
    let findings = run("FIELD_KIND_CHANGED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "pkg.C.v");
    assert_eq!(findings[0].facts.code, Code::ModifierAdded);
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("read-only"));
    assert_eq!(findings[0].facts.name, "v");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("pkg.C"));
}

#[test]
fn a_writable_field_that_gains_a_getter_and_setter_is_not_a_read_only_property() {
    let old = snapshot(vec![
        class("C"),
        member("C", "v", Kind::Field, Some("bool")),
    ]);
    let new = snapshot(vec![
        class("C"),
        with_modifiers(member("C", "v", Kind::Property, Some("bool")), &["get"]),
        with_modifiers(member("C", "v=", Kind::Property, Some("bool")), &["set"]),
    ]);
    assert!(run("FIELD_KIND_CHANGED", &old, &new).is_empty());
}

/// A getter of the class `C` that returns `ty`, as the pages record one.
fn getter(ty: &str) -> Symbol {
    let mut getter = with_modifiers(member("C", "v", Kind::Property, Some(ty)), &["get"]);
    getter.signature = Some(breakdance::model::Signature {
        params: vec![],
        returns: Some(breakdance::model::TypeRef::text(ty)),
        throws: vec![],
    });
    getter
}

#[test]
fn a_getter_that_becomes_a_field_of_the_same_type_is_not_reported() {
    let old = snapshot(vec![class("C"), getter("int")]);
    let new = snapshot(vec![class("C"), member("C", "v", Kind::Field, Some("int"))]);
    assert_eq!(
        about(&checked(&old, &new), "pkg.C.v"),
        Vec::<&Finding>::new()
    );
}

#[test]
fn a_getter_that_becomes_a_final_field_of_the_same_type_is_not_reported() {
    let old = snapshot(vec![class("C"), getter("int")]);
    let field = with_modifiers(member("C", "v", Kind::Field, Some("int")), &["final"]);
    let new = snapshot(vec![class("C"), field]);
    assert_eq!(
        about(&checked(&old, &new), "pkg.C.v"),
        Vec::<&Finding>::new()
    );
}

#[test]
fn a_getter_that_becomes_a_field_of_another_type_is_reported_once_for_its_readers() {
    let old = snapshot(vec![class("C"), getter("int")]);
    let new = snapshot(vec![
        class("C"),
        member("C", "v", Kind::Field, Some("String")),
    ]);
    let findings = checked(&old, &new);
    let found = about(&findings, "pkg.C.v");
    assert!(!found.is_empty());
    assert!(found.iter().all(|f| f.severity == Severity::Breaking));
}

#[test]
fn a_getter_that_becomes_a_field_that_may_be_null_is_reported() {
    let old = snapshot(vec![class("C"), getter("int")]);
    let new = snapshot(vec![
        class("C"),
        member("C", "v", Kind::Field, Some("int?")),
    ]);
    assert!(!about(&checked(&old, &new), "pkg.C.v").is_empty());
}

#[test]
fn a_field_that_becomes_a_getter_is_still_reported_as_read_only() {
    let old = snapshot(vec![class("C"), member("C", "v", Kind::Field, Some("int"))]);
    let new = snapshot(vec![class("C"), getter("int")]);
    let findings = checked(&old, &new);
    assert!(
        about(&findings, "pkg.C.v")
            .iter()
            .any(|f| f.rule == "FIELD_KIND_CHANGED")
    );
}

#[test]
fn a_getter_and_setter_that_become_a_final_field_still_report_the_lost_setter() {
    let mut setter = with_modifiers(member("C", "v", Kind::Property, Some("int")), &["set"]);
    setter.id = "pkg.C.v=".into();
    let old = snapshot(vec![class("C"), getter("int"), setter]);
    let field = with_modifiers(member("C", "v", Kind::Field, Some("int")), &["final"]);
    let new = snapshot(vec![class("C"), field]);
    assert!(!about(&checked(&old, &new), "pkg.C.v=").is_empty());
}

#[test]
fn a_getter_that_becomes_a_method_is_reported_once() {
    let old = snapshot(vec![class("C"), getter("int")]);
    let new = snapshot(vec![class("C"), method("C", "v", &[], Some("int"))]);
    let findings = checked(&old, &new);
    let found = about(&findings, "pkg.C.v");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].severity, Severity::Breaking);
}

#[test]
fn a_getter_that_becomes_a_method_of_another_return_type_is_reported() {
    let old = snapshot(vec![class("C"), getter("int")]);
    let new = snapshot(vec![class("C"), method("C", "v", &[], Some("String"))]);
    assert!(!about(&checked(&old, &new), "pkg.C.v").is_empty());
}
