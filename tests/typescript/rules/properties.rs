//! TypeScript rule tests: properties.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use super_ast::languages::typescript::rules::properties::*;
use super_ast::model::*;

#[test]
fn readonly_added_reports_a_property_that_gains_readonly() {
    let old = snapshot(vec![class("Point"), property("Point", "x", false, false)]);
    let new = snapshot(vec![class("Point"), property("Point", "x", false, true)]);
    let findings = run(&ReadonlyAdded, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "Point.x");
    assert_eq!(findings[0].message, "Point.x became readonly");
}

#[test]
fn optional_to_required_reports_an_interface_member_made_required() {
    let opts = || member(None, "Opts", Kind::Interface);
    let old = snapshot(vec![opts(), property("Opts", "timeout", true, false)]);
    let new = snapshot(vec![opts(), property("Opts", "timeout", false, false)]);
    let findings = run(&PropertyOptionalToRequired, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "Opts.timeout");
    assert_eq!(findings[0].message, "Opts.timeout became required");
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
    assert!(run(&PropertyOptionalToRequired, &old, &new).is_empty());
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
    assert_eq!(
        findings[0].message,
        "Point.x property type changed: number -> string"
    );
}
