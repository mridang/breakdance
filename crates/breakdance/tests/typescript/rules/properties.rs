//! TypeScript rule tests: properties.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use breakdance::languages::typescript::rules::*;
use breakdance::model::*;

#[test]
fn readonly_added_reports_a_property_that_gains_readonly() {
    let old = snapshot(vec![class("Point"), property("Point", "x", false, false)]);
    let new = snapshot(vec![class("Point"), property("Point", "x", false, true)]);
    let findings = run(&MemberReadonlyAdded, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "Point.x");
    assert_eq!(findings[0].facts.code, Code::ModifierAdded);
    assert_eq!(findings[0].facts.kind, "property");
    assert_eq!(findings[0].facts.name, "x");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("Point"));
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("read-only"));
    assert_eq!(
        findings[0].message,
        "The property x is now read-only. Code that writes to it fails."
    );
}

#[test]
fn optional_to_required_reports_an_interface_member_made_required() {
    let opts = || member(None, "Opts", Kind::Interface);
    let old = snapshot(vec![opts(), property("Opts", "timeout", true, false)]);
    let new = snapshot(vec![opts(), property("Opts", "timeout", false, false)]);
    let findings = run(&PropertyRequiredChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "Opts.timeout");
    assert_eq!(findings[0].facts.code, Code::ModifierAdded);
    assert_eq!(findings[0].facts.kind, "property");
    assert_eq!(findings[0].facts.name, "timeout");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("Opts"));
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("required"));
    assert_eq!(
        findings[0].message,
        "The property timeout is now required. Code that leaves it out fails."
    );
}

#[test]
fn optional_to_required_ignores_a_class_property() {
    let old = snapshot(vec![
        class("Opts"),
        property("Opts", "timeout", true, false),
    ]);
    let new = snapshot(vec![
        class("Opts"),
        property("Opts", "timeout", false, false),
    ]);
    assert!(run(&PropertyRequiredChanged, &old, &new).is_empty());
}

#[test]
fn property_type_changed_reports_the_old_and_new_type() {
    let mut before = property("Point", "x", false, false);
    before.ty = Some(TypeRef::text("number"));
    let mut after = property("Point", "x", false, false);
    after.ty = Some(TypeRef::text("string"));
    let old = snapshot(vec![class("Point"), before]);
    let new = snapshot(vec![class("Point"), after]);
    let findings = run(&PropertyTypeChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::TypeChanged);
    assert_eq!(findings[0].facts.kind, "property");
    assert_eq!(findings[0].facts.name, "x");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("Point"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("number"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("string"));
    assert_eq!(
        findings[0].message,
        "The type of the property x changed from number to string. Code that expects number fails."
    );
}

#[test]
fn an_index_signature_whose_value_type_changes_is_reported() {
    let index = |ty: &str| {
        let mut s = member(Some("Bag"), "[string]", breakdance::model::Kind::Property);
        s.ty = Some(breakdance::model::TypeRef::text(ty));
        snapshot(vec![
            member(None, "Bag", breakdance::model::Kind::Interface),
            s,
        ])
    };
    let findings = run(&PropertyTypeChanged, &index("number"), &index("string"));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.name, "[string]");
}

fn typed(ty: &str) -> breakdance::model::Snapshot {
    let mut p = property("Config", "nested", false, false);
    p.ty = Some(TypeRef::text(ty));
    snapshot(vec![member(None, "Config", Kind::Interface), p])
}

#[test]
fn an_object_type_that_gains_an_optional_member_is_not_reported() {
    let old = typed("{ x: number }");
    let new = typed("{ x: number; y?: number }");
    assert!(run(&PropertyTypeChanged, &old, &new).is_empty());
}

#[test]
fn an_object_type_that_gains_a_required_member_is_reported() {
    let old = typed("{ x: number }");
    let new = typed("{ x: number; y: number }");
    assert_eq!(run(&PropertyTypeChanged, &old, &new).len(), 1);
}

#[test]
fn an_object_type_that_loses_an_optional_member_is_reported() {
    let old = typed("{ x: number; y?: number }");
    let new = typed("{ x: number }");
    assert_eq!(run(&PropertyTypeChanged, &old, &new).len(), 1);
}
