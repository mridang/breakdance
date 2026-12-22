//! Rule order and object removal: the registry order, removed public objects and constructors, and
//! removed supertypes.

use super::*;
use breakdance::model::Kind;
use std::collections::BTreeSet;

#[test]
fn the_registry_lists_every_dart_rule_once() {
    let all = rules();
    let ids: Vec<&str> = all.iter().map(|r| r.id()).collect();
    let unique: BTreeSet<&str> = ids.iter().copied().collect();
    assert_eq!(unique.len(), ids.len());
    assert_eq!(all.len(), 28);
}

#[test]
fn removing_a_public_method_is_object_declaration_removed() {
    let old = snapshot(vec![class("C"), method("C", "run", &[], None)]);
    let new = snapshot(vec![class("C")]);
    let findings = run("OBJECT_DECLARATION_REMOVED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "pkg.C.run");
    assert_eq!(
        findings[0].message,
        "The method run was removed. Code that uses it fails."
    );
    assert_eq!(findings[0].facts.code, Code::DeclarationRemoved);
    assert_eq!(findings[0].facts.kind, "method");
    assert_eq!(findings[0].facts.name, "run");
    assert_eq!(findings[0].facts.owner.as_deref(), Some("pkg.C"));
}

#[test]
fn removing_an_enum_constructor_or_an_object_member_is_not_object_declaration_removed() {
    let en = public(Symbol::new("pkg.E", Kind::Enum, "E"));
    let ctor = member("E", "E", Kind::Constructor, None);
    let to_string = member("C", "toString", Kind::Method, None);
    let old = snapshot(vec![en, ctor, class("C"), to_string]);
    let new = snapshot(vec![class("E"), class("C")]);
    assert!(run("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty());
}

#[test]
fn removing_a_supertype_is_supertype_removed() {
    let old = snapshot(vec![with_supers(class("C"), &["Base"]), class("Base")]);
    let new = snapshot(vec![class("C"), class("Base")]);
    let findings = run("TYPE_SUPERTYPE_REMOVED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The class C no longer extends or implements Base. Code that uses it that way fails."
    );
    assert_eq!(findings[0].facts.code, Code::ParentRemoved);
    assert_eq!(findings[0].facts.kind, "class");
    assert_eq!(findings[0].facts.name, "C");
    assert_eq!(findings[0].facts.before.as_deref(), Some("Base"));
}

/// A class read from the dartdoc fixture, removed from the new snapshot. Its package is the
/// package name, and its namespace the library.
#[test]
fn a_removed_dartdoc_class_names_its_package_and_its_library() {
    let old = crate::common::html_snap();
    let mut new = crate::common::html_snap();
    let client = old
        .symbols
        .iter()
        .find(|s| s.name == "Client")
        .unwrap()
        .id
        .clone();
    new.symbols.retain(|s| s.id != client);
    let findings = run("OBJECT_DECLARATION_REMOVED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, client);
    assert_eq!(findings[0].facts.package.as_deref(), Some("demo_lib"));
    assert_eq!(
        findings[0].facts.namespace.as_deref(),
        Some("package:demo_lib/demo_lib.dart")
    );
    assert_eq!(findings[0].facts.kind, "class");
    assert_eq!(findings[0].facts.name, "Client");
}

#[test]
fn the_members_of_a_removed_declaration_are_told_by_its_own_finding() {
    let old = snapshot(vec![class("C"), method("C", "run", &[], None)]);
    let new = snapshot(vec![]);
    let findings = run("OBJECT_DECLARATION_REMOVED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "pkg.C");
}

#[test]
fn a_member_that_a_mixin_the_class_now_applies_provides_is_not_removed() {
    let old = snapshot(vec![
        class("C"),
        method("C", "moves", &[], None),
        class("Mover"),
    ]);
    let new = snapshot(vec![
        with_supers(class("C"), &["Mover"]),
        class("Mover"),
        method("Mover", "moves", &[], None),
    ]);
    assert!(run("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty());
}

#[test]
fn a_member_that_a_class_unrelated_to_it_declares_is_still_removed() {
    let old = snapshot(vec![
        class("C"),
        method("C", "moves", &[], None),
        class("Mover"),
    ]);
    let new = snapshot(vec![
        class("C"),
        class("Mover"),
        method("Mover", "moves", &[], None),
    ]);
    assert_eq!(run("OBJECT_DECLARATION_REMOVED", &old, &new).len(), 1);
}

/// An extension type whose page lists `supers` and whose unnamed constructor takes `representation`.
fn extension_type(supers: &[&str], representation: &str) -> Vec<Symbol> {
    let mut ext = with_supers(class("X"), supers);
    ext.ext
        .insert("dartKind".into(), serde_json::json!("extension_type"));
    let ctor = method("X", "new", &[("v", representation, false)], None);
    vec![ext, ctor]
}

#[test]
fn the_representation_type_of_an_extension_type_is_not_a_removed_supertype() {
    let old = snapshot(extension_type(&["int"], "int"));
    let new = snapshot(extension_type(&[], "String"));
    assert!(run("TYPE_SUPERTYPE_REMOVED", &old, &new).is_empty());
}

#[test]
fn another_supertype_an_extension_type_drops_is_still_a_removed_supertype() {
    let old = snapshot(extension_type(&["int", "Base"], "int"));
    let new = snapshot(extension_type(&[], "String"));
    let findings = run("TYPE_SUPERTYPE_REMOVED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.before.as_deref(), Some("Base"));
}
