//! TypeScript rule tests: a public symbol newly marked `@internal`.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use breakdance::ir::rule::Severity;
use breakdance::languages::typescript::rules::*;
use breakdance::model::*;

/// A public method of `Store` that is marked `@internal` when `internal` is set.
fn get(internal: bool) -> Symbol {
    Symbol {
        internal,
        ..member(Some("Store"), "get", Kind::Method)
    }
}

#[test]
fn internal_marked_public_method_is_reported() {
    let old = snapshot(vec![class("Store"), get(false)]);
    let new = snapshot(vec![class("Store"), get(true)]);
    let findings = run(&ObjectInternalAdded, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "OBJECT_INTERNAL_ADDED");
    assert_eq!(findings[0].severity, Severity::Breaking);
    assert_eq!(findings[0].symbol, "Store.get");
    assert_eq!(findings[0].facts.code, Code::AccessReduced);
    assert_eq!(findings[0].facts.kind, "method");
    assert_eq!(findings[0].facts.name, "get");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("Store"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("public"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("internal"));
    assert_eq!(
        findings[0].message,
        "The method get changed from public to internal. Some outside code can no longer use it as before."
    );
}

#[test]
fn already_internal_method_is_not_reported_again() {
    let old = snapshot(vec![class("Store"), get(true)]);
    let new = snapshot(vec![class("Store"), get(true)]);
    assert!(run(&ObjectInternalAdded, &old, &new).is_empty());
}

#[test]
fn internal_marked_class_is_reported() {
    let old = snapshot(vec![class("Store")]);
    let new = snapshot(vec![Symbol {
        internal: true,
        ..class("Store")
    }]);
    let findings = run(&ObjectInternalAdded, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "Store");
    assert_eq!(findings[0].facts.code, Code::AccessReduced);
    assert_eq!(findings[0].facts.kind, "class");
    assert_eq!(findings[0].facts.name, "Store");
    assert_eq!(findings[0].facts.before.as_deref(), Some("public"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("internal"));
}

#[test]
fn internal_marked_private_method_is_not_api() {
    let private = |internal| Symbol {
        visibility: breakdance::model::Visibility::Private,
        internal,
        ..member(Some("Store"), "get", Kind::Method)
    };
    let old = snapshot(vec![class("Store"), private(false)]);
    let new = snapshot(vec![class("Store"), private(true)]);
    assert!(run(&ObjectInternalAdded, &old, &new).is_empty());
}
