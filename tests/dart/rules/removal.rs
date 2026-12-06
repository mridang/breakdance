//! Rule order and object removal: the registry order, removed public objects and constructors, and
//! removed supertypes.

use super::*;
use std::collections::BTreeSet;
use breakdance::model::Kind;

#[test]
fn the_registry_lists_every_dart_rule_once() {
    let all = rules();
    let ids: Vec<&str> = all.iter().map(|r| r.id()).collect();
    let unique: BTreeSet<&str> = ids.iter().copied().collect();
    assert_eq!(unique.len(), ids.len());
    assert_eq!(all.len(), 26);
}

#[test]
fn removing_a_public_method_is_object_declaration_removed() {
    let old = snapshot(vec![class("C"), method("C", "run", &[], None)]);
    let new = snapshot(vec![class("C")]);
    let findings = run("OBJECT_DECLARATION_REMOVED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "pkg.C.run");
    assert_eq!(findings[0].message, "public Method pkg.C.run was removed");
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
        "public pkg.C no longer has the supertype Base"
    );
}
