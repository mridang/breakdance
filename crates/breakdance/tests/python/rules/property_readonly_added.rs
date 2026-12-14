//! PROPERTY_READONLY_ADDED: a property loses its setter and becomes read-only.

use super::testing::{class, member, package, run};
use breakdance::languages::python::rules::property_readonly_added::*;
use breakdance::model::Kind;

/// The class `pkg.C` holding the property `pkg.C.p`, read-only or not.
fn with(readonly: bool) -> breakdance::model::Snapshot {
    let mut p = member("pkg.C.p", Kind::Property, "pkg.C");
    if readonly {
        p.modifiers.push("readonly".into());
    }
    package(vec![class("pkg.C", "pkg"), p])
}

#[test]
fn a_property_that_becomes_read_only_is_one_finding() {
    let findings = run(&PropertyReadonlyAdded, &with(false), &with(true));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "pkg.C.p");
    assert_eq!(
        findings[0].message,
        "The property p is now read-only. Code that writes to it fails."
    );
}

#[test]
fn a_property_already_read_only_gives_no_finding() {
    assert!(run(&PropertyReadonlyAdded, &with(true), &with(true)).is_empty());
}

#[test]
fn a_property_that_gains_a_setter_gives_no_finding() {
    assert!(run(&PropertyReadonlyAdded, &with(true), &with(false)).is_empty());
}

/// The class `pkg.D` holding the field `pkg.D.a`, read-only or not, as a frozen dataclass sets it.
fn field(readonly: bool) -> breakdance::model::Snapshot {
    let mut a = member("pkg.D.a", Kind::Field, "pkg.D");
    if readonly {
        a.modifiers.push("readonly".into());
    }
    package(vec![class("pkg.D", "pkg"), a])
}

#[test]
fn a_field_that_becomes_read_only_is_one_finding() {
    let findings = run(&PropertyReadonlyAdded, &field(false), &field(true));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "pkg.D.a");
    assert_eq!(
        findings[0].message,
        "The field a is now read-only. Code that writes to it fails."
    );
}

#[test]
fn a_field_already_read_only_gives_no_finding() {
    assert!(run(&PropertyReadonlyAdded, &field(true), &field(true)).is_empty());
}

#[test]
fn a_read_only_property_names_the_read_only_modifier() {
    use breakdance::ir::taxonomy::Code;
    let findings = run(&PropertyReadonlyAdded, &with(false), &with(true));
    assert_eq!(findings[0].facts.code, Code::ModifierAdded);
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("read-only"));
    assert_eq!(findings[0].facts.name, "p");
}
