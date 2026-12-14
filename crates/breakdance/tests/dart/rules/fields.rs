//! Field and property rules: type changes, becoming final, and becoming a read-only property.

use super::*;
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
