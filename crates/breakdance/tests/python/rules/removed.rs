//! OBJECT_DECLARATION_REMOVED: a public member of a shared container disappears from the new snapshot.

use super::testing::{class, member, package, run, without};
use breakdance::languages::python::rules::object_declaration_removed::*;
use breakdance::model::Kind;

fn method(parent: &str, name: &str) -> breakdance::model::Symbol {
    member(&format!("{parent}.{name}"), Kind::Method, parent)
}

#[test]
fn identical_snapshots_give_no_findings() {
    let snap = package(vec![class("pkg.C", "pkg"), method("pkg.C", "m")]);
    assert!(run(&ObjectDeclarationRemoved, &snap, &snap).is_empty());
}

#[test]
fn removing_a_public_method_is_one_finding_with_the_kind_and_path() {
    let old = package(vec![class("pkg.C", "pkg"), method("pkg.C", "m")]);
    let new = without(&old, "pkg.C.m");
    let findings = run(&ObjectDeclarationRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "OBJECT_DECLARATION_REMOVED");
    assert_eq!(findings[0].symbol, "pkg.C.m");
    assert_eq!(
        findings[0].message,
        "The method m was removed. Code that uses it fails."
    );
}

#[test]
fn removing_a_private_method_gives_no_finding() {
    let mut private = method("pkg.C", "_m");
    private.visibility = breakdance::model::Visibility::Private;
    let old = package(vec![class("pkg.C", "pkg"), private]);
    let new = without(&old, "pkg.C._m");
    assert!(run(&ObjectDeclarationRemoved, &old, &new).is_empty());
}

#[test]
fn removing_a_class_reports_the_class_and_not_its_members() {
    let old = package(vec![class("pkg.C", "pkg"), method("pkg.C", "m")]);
    let new = without(&without(&old, "pkg.C"), "pkg.C.m");
    let findings = run(&ObjectDeclarationRemoved, &old, &new);
    let symbols: Vec<&str> = findings.iter().map(|f| f.symbol.as_str()).collect();
    assert_eq!(symbols, ["pkg.C"]);
}

#[test]
fn a_removed_method_carries_its_code_name_kind_owner_and_package() {
    let old = package(vec![class("pkg.C", "pkg"), method("pkg.C", "m")]);
    let new = package(vec![class("pkg.C", "pkg")]);
    let findings = run(&ObjectDeclarationRemoved, &old, &new);
    let facts = &findings[0].facts;
    assert_eq!(
        facts.code,
        breakdance::ir::taxonomy::Code::DeclarationRemoved
    );
    assert_eq!(facts.kind, "method");
    assert_eq!(facts.name, "m");
    assert_eq!(facts.owner.as_deref(), Some("pkg.C"));
    assert_eq!(facts.package.as_deref(), Some("pkg"));
    assert_eq!(facts.namespace.as_deref(), Some("pkg"));
}

#[test]
fn a_snapshot_with_several_roots_names_the_symbols_own_root_as_package() {
    let mut old = package(vec![class("pkg.Gone", "pkg")]);
    old.package = String::new();
    let mut new = without(&old, "pkg.Gone");
    new.package = String::new();

    let findings = run(&ObjectDeclarationRemoved, &old, &new);

    assert_eq!(findings[0].facts.package.as_deref(), Some("pkg"));
}
