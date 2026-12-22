//! INTERFACE_MEMBER_ADDED: a member is added to a Protocol or an abstract base class, or a required key to a TypedDict.

use super::testing::{base, class, member, package, run};
use breakdance::languages::python::rules::interface_member_added::*;
use breakdance::model::{Kind, Symbol};

fn protocol() -> Symbol {
    member("pkg.P", Kind::Protocol, "pkg")
}

/// The class `pkg.C` with an `ABC` base.
fn abc() -> Symbol {
    let mut c = class("pkg.C", "pkg");
    c.supertypes.push(base("ABC"));
    c
}

#[test]
fn a_member_added_to_a_protocol_is_one_finding() {
    let old = package(vec![protocol(), member("pkg.P.run", Kind::Method, "pkg.P")]);
    let new = package(vec![
        protocol(),
        member("pkg.P.run", Kind::Method, "pkg.P"),
        member("pkg.P.close", Kind::Method, "pkg.P"),
    ]);
    let findings = run(&InterfaceMemberAdded, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "pkg.P now requires the method close. Every implementation must add it."
    );
}

#[test]
fn an_abstract_member_added_to_an_abc_is_one_finding() {
    let old = package(vec![abc()]);
    let mut run_method = member("pkg.C.run", Kind::Method, "pkg.C");
    run_method.modifiers.push("abstract".into());
    let new = package(vec![abc(), run_method]);
    let findings = run(&InterfaceMemberAdded, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "pkg.C now requires the method run. Every implementation must add it."
    );
}

#[test]
fn a_concrete_member_added_to_an_abc_gives_no_finding() {
    let old = package(vec![abc()]);
    let new = package(vec![abc(), member("pkg.C.helper", Kind::Method, "pkg.C")]);
    assert!(run(&InterfaceMemberAdded, &old, &new).is_empty());
}

#[test]
fn a_member_added_to_a_plain_class_gives_no_finding() {
    let old = package(vec![class("pkg.C", "pkg")]);
    let new = package(vec![
        class("pkg.C", "pkg"),
        member("pkg.C.run", Kind::Method, "pkg.C"),
    ]);
    assert!(run(&InterfaceMemberAdded, &old, &new).is_empty());
}

#[test]
fn a_member_added_to_a_protocol_names_the_owner_the_kind_and_the_member() {
    use breakdance::ir::taxonomy::Code;
    let old = package(vec![protocol(), member("pkg.P.run", Kind::Method, "pkg.P")]);
    let new = package(vec![
        protocol(),
        member("pkg.P.run", Kind::Method, "pkg.P"),
        member("pkg.P.stop", Kind::Method, "pkg.P"),
    ]);
    let findings = run(&InterfaceMemberAdded, &old, &new);
    let facts = &findings[0].facts;
    assert_eq!(facts.code, Code::MemberRequirementAdded);
    assert_eq!(facts.owner.as_deref(), Some("pkg.P"));
    assert_eq!(facts.kind, "method");
    assert_eq!(facts.name, "stop");
}

/// The typed dictionary `pkg.D` whose bases are `bases`.
fn typed_dict(bases: &[&str]) -> Symbol {
    let mut d = member("pkg.D", Kind::Struct, "pkg");
    d.supertypes.extend(bases.iter().map(|text| base(text)));
    d
}

/// The key `pkg.D.k` of a typed dictionary, annotated `ty`.
fn key(ty: &str) -> Symbol {
    let mut k = member("pkg.D.k", Kind::Field, "pkg.D");
    k.ty = Some(breakdance::model::TypeRef::text(ty));
    k
}

#[test]
fn a_required_key_added_to_a_typed_dictionary_is_one_finding() {
    let old = package(vec![typed_dict(&["typing.TypedDict"])]);
    let new = package(vec![typed_dict(&["typing.TypedDict"]), key("int")]);
    let findings = run(&InterfaceMemberAdded, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "pkg.D now requires the field k. Every implementation must add it."
    );
}

#[test]
fn a_not_required_key_added_to_a_typed_dictionary_gives_no_finding() {
    let old = package(vec![typed_dict(&["TypedDict"])]);
    let new = package(vec![typed_dict(&["TypedDict"]), key("NotRequired[int]")]);
    assert!(run(&InterfaceMemberAdded, &old, &new).is_empty());
}

#[test]
fn a_key_added_to_a_typed_dictionary_that_is_not_total_gives_no_finding() {
    let bases = ["TypedDict", "total=False"];
    let old = package(vec![typed_dict(&bases)]);
    let new = package(vec![typed_dict(&bases), key("int")]);
    assert!(run(&InterfaceMemberAdded, &old, &new).is_empty());
}

#[test]
fn a_key_added_to_a_typed_dictionary_whose_source_says_total_false_gives_no_finding() {
    let not_total = || {
        let mut d = typed_dict(&["TypedDict"]);
        d.ext.insert("typeddict.not_total".into(), true.into());
        d
    };
    let old = package(vec![not_total()]);
    let new = package(vec![not_total(), key("int")]);
    assert!(run(&InterfaceMemberAdded, &old, &new).is_empty());
}

#[test]
fn a_key_added_to_a_typed_dictionary_that_is_total_is_still_one_finding() {
    let old = package(vec![typed_dict(&["TypedDict"])]);
    let new = package(vec![typed_dict(&["TypedDict"]), key("int")]);
    assert_eq!(run(&InterfaceMemberAdded, &old, &new).len(), 1);
}
