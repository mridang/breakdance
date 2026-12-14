//! TypeScript rule tests: protected members of exported classes, which subclasses reach.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use breakdance::languages::typescript::rules::*;
use breakdance::model::Visibility as ModelVisibility;
use breakdance::model::*;

/// A protected member of `parent`.
fn protected(parent: &str, name: &str, kind: Kind) -> Symbol {
    Symbol {
        visibility: ModelVisibility::Protected,
        ..member(Some(parent), name, kind)
    }
}

#[test]
fn removed_protected_method_is_reported() {
    let old = snapshot(vec![
        class("Store"),
        protected("Store", "load", Kind::Method),
    ]);
    let new = snapshot(vec![class("Store")]);
    let findings = run(&ObjectDeclarationRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "Store.load");
    assert_eq!(
        findings[0].message,
        "The method load was removed. Code that uses it fails."
    );
    assert_eq!(findings[0].facts.code, Code::DeclarationRemoved);
    assert_eq!(findings[0].facts.kind, "method");
    assert_eq!(findings[0].facts.name, "load");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("Store"));
}

#[test]
fn protected_method_narrowed_to_private_is_reported() {
    let old = snapshot(vec![
        class("Store"),
        protected("Store", "load", Kind::Method),
    ]);
    let new = snapshot(vec![
        class("Store"),
        Symbol {
            visibility: ModelVisibility::Private,
            ..member(Some("Store"), "load", Kind::Method)
        },
    ]);
    let findings = run(&ObjectVisibilityNarrowed, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "Store.load");
    assert_eq!(
        findings[0].message,
        "The method load changed from protected to private. Some outside code can no longer use it as before."
    );
    assert_eq!(findings[0].facts.code, Code::AccessReduced);
    assert_eq!(findings[0].facts.kind, "method");
    assert_eq!(findings[0].facts.name, "load");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("Store"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("protected"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("private"));
}

#[test]
fn protected_method_made_public_is_not_narrowed() {
    let old = snapshot(vec![
        class("Store"),
        protected("Store", "load", Kind::Method),
    ]);
    let new = snapshot(vec![
        class("Store"),
        member(Some("Store"), "load", Kind::Method),
    ]);
    assert!(run(&ObjectVisibilityNarrowed, &old, &new).is_empty());
}

#[test]
fn protected_method_of_an_unexported_class_is_not_api() {
    let hidden = Symbol {
        visibility: ModelVisibility::Private,
        ..class("Store")
    };
    let old = snapshot(vec![
        hidden.clone(),
        protected("Store", "load", Kind::Method),
    ]);
    let new = snapshot(vec![hidden]);
    assert!(run(&ObjectDeclarationRemoved, &old, &new).is_empty());
}

#[test]
fn protected_method_parameter_type_change_is_reported() {
    let old = snapshot(vec![
        class("Client"),
        Symbol {
            visibility: ModelVisibility::Protected,
            ..callable(
                Some("Client"),
                "send",
                &[("payload", "string", false)],
                None,
            )
        },
    ]);
    let new = snapshot(vec![
        class("Client"),
        Symbol {
            visibility: ModelVisibility::Protected,
            ..callable(
                Some("Client"),
                "send",
                &[("payload", "number", false)],
                None,
            )
        },
    ]);
    let findings = run(&ParameterTypeChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The parameter payload of the method send changed from string to number. Code written for the old type can fail."
    );
    assert_eq!(findings[0].facts.code, Code::ParameterTypeChanged);
    assert_eq!(findings[0].facts.kind, "method");
    assert_eq!(findings[0].facts.name, "send");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("Client"));
    assert_eq!(findings[0].facts.parameter.as_deref(), Some("payload"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("string"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("number"));
}
