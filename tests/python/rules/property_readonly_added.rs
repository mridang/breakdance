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
    assert_eq!(findings[0].message, "property pkg.C.p became read-only");
}

#[test]
fn a_property_already_read_only_gives_no_finding() {
    assert!(run(&PropertyReadonlyAdded, &with(true), &with(true)).is_empty());
}

#[test]
fn a_property_that_gains_a_setter_gives_no_finding() {
    assert!(run(&PropertyReadonlyAdded, &with(true), &with(false)).is_empty());
}
