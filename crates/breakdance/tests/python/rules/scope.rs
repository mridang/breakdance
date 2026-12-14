//! MEMBER_STATIC_ADDED and MEMBER_STATIC_REMOVED: a method stops or starts taking its receiver.

use super::testing::{class, member, package, run};
use breakdance::languages::python::rules::member_static_added::*;
use breakdance::languages::python::rules::member_static_removed::*;
use breakdance::model::Kind;

/// A method `pkg.C.m` with the given modifier words, inside the class `pkg.C`.
fn method(modifiers: &[&str]) -> breakdance::model::Symbol {
    let mut s = member("pkg.C.m", Kind::Method, "pkg.C");
    s.modifiers = modifiers.iter().map(|m| m.to_string()).collect();
    s
}

fn with(m: breakdance::model::Symbol) -> breakdance::model::Snapshot {
    package(vec![class("pkg.C", "pkg"), m])
}

#[test]
fn an_instance_method_that_becomes_static_is_one_finding() {
    let old = with(method(&[]));
    let new = with(method(&["static"]));
    let findings = run(&MemberStaticAdded, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The method m is now static. Code that uses it through an instance can fail."
    );
}

#[test]
fn an_instance_method_that_becomes_a_classmethod_is_one_finding() {
    let old = with(method(&[]));
    let new = with(method(&["classmethod"]));
    let findings = run(&MemberStaticAdded, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].message, "The method m is now classmethod.");
}

#[test]
fn a_static_method_that_becomes_an_instance_method_is_one_finding() {
    let old = with(method(&["static"]));
    let new = with(method(&[]));
    assert_eq!(run(&MemberStaticRemoved, &old, &new).len(), 1);
    assert!(run(&MemberStaticAdded, &old, &new).is_empty());
}

#[test]
fn an_unchanged_scope_gives_no_finding() {
    let old = with(method(&["classmethod"]));
    assert!(run(&MemberStaticAdded, &old, &old).is_empty());
    assert!(run(&MemberStaticRemoved, &old, &old).is_empty());
}

/// A class attribute `pkg.C.a` with the given modifier words, inside the class `pkg.C`.
fn attribute(modifiers: &[&str]) -> breakdance::model::Symbol {
    let mut s = member("pkg.C.a", Kind::Field, "pkg.C");
    s.modifiers = modifiers.iter().map(|m| m.to_string()).collect();
    s
}

#[test]
fn a_class_attribute_that_becomes_an_instance_attribute_is_one_finding() {
    let old = package(vec![class("pkg.C", "pkg"), attribute(&["static"])]);
    let new = package(vec![class("pkg.C", "pkg"), attribute(&[])]);
    let findings = run(&MemberStaticRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The field a is no longer static. Code that uses it without an instance fails."
    );
}

#[test]
fn an_instance_attribute_that_becomes_a_class_attribute_gives_no_finding() {
    let old = package(vec![class("pkg.C", "pkg"), attribute(&[])]);
    let new = package(vec![class("pkg.C", "pkg"), attribute(&["static"])]);
    assert!(run(&MemberStaticRemoved, &old, &new).is_empty());
}

#[test]
fn each_scope_direction_names_the_modifier_and_the_scope_words() {
    use breakdance::ir::taxonomy::Code;
    let findings = run(
        &MemberStaticAdded,
        &with(method(&[])),
        &with(method(&["static"])),
    );
    assert_eq!(findings[0].facts.code, Code::ModifierAdded);
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("static"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("instance"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("static"));

    let findings = run(
        &MemberStaticAdded,
        &with(method(&[])),
        &with(method(&["classmethod"])),
    );
    assert_eq!(findings[0].facts.code, Code::ModifierAdded);
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("classmethod"));

    let findings = run(
        &MemberStaticAdded,
        &with(method(&["static"])),
        &with(method(&["classmethod"])),
    );
    assert_eq!(findings[0].facts.code, Code::ModifierRemoved);
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("static"));
    assert_eq!(findings[0].facts.before.as_deref(), Some("static"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("classmethod"));

    let findings = run(
        &MemberStaticAdded,
        &with(method(&["classmethod"])),
        &with(method(&["static"])),
    );
    assert_eq!(findings[0].facts.code, Code::ModifierAdded);
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("static"));

    let findings = run(
        &MemberStaticRemoved,
        &with(method(&["static"])),
        &with(method(&[])),
    );
    assert_eq!(findings[0].facts.code, Code::ModifierRemoved);
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("static"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("instance"));

    let findings = run(
        &MemberStaticRemoved,
        &with(method(&["classmethod"])),
        &with(method(&[])),
    );
    assert_eq!(findings[0].facts.code, Code::ModifierRemoved);
    assert_eq!(findings[0].facts.modifier.as_deref(), Some("classmethod"));
}
