//! Breakages of a public type's kind: changed kind, and gained abstract or final.

use super::builders::*;
use super::support::*;
use breakdance::ir::taxonomy::Code;
use breakdance::languages::java::rules::class_abstract_added::ClassAbstractAdded;
use breakdance::languages::java::rules::class_final_added::ClassFinalAdded;
use breakdance::languages::java::rules::class_kind_changed::ClassKindChanged;
use breakdance::model::Snapshot;

#[test]
fn a_type_that_changes_kind_is_reported_once() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![sym("p.A", "interface", "public", None, &[])]);
    assert_eq!(reported(&run(&ClassKindChanged, &old, &new)), ["p.A"]);
}

#[test]
fn a_type_that_keeps_its_kind_is_not_reported_as_changed() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![class("p.A", "public", &["final"])]);
    assert!(run(&ClassKindChanged, &old, &new).is_empty());
}

#[test]
fn a_class_that_gains_abstract_is_reported() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![class("p.A", "public", &["abstract"])]);
    assert_eq!(reported(&run(&ClassAbstractAdded, &old, &new)), ["p.A"]);
}

#[test]
fn an_abstract_class_that_stays_abstract_is_not_reported() {
    let old = snapshot(vec![class("p.A", "public", &["abstract"])]);
    let new = snapshot(vec![class("p.A", "public", &["abstract"])]);
    assert!(run(&ClassAbstractAdded, &old, &new).is_empty());
}

#[test]
fn a_class_that_gains_final_is_reported() {
    let old = snapshot(vec![class("p.A", "public", &[]), constructor("public")]);
    let new = snapshot(vec![
        class("p.A", "public", &["final"]),
        constructor("public"),
    ]);
    assert_eq!(reported(&run(&ClassFinalAdded, &old, &new)), ["p.A"]);
}

/// A constructor of `p.A` with the given visibility.
fn constructor(vis: &str) -> serde_json::Value {
    sym("p.A#<init>()", "constructor", vis, Some("p.A"), &[])
}

#[test]
fn a_class_with_a_protected_constructor_that_gains_final_is_reported() {
    let old = snapshot(vec![class("p.A", "public", &[]), constructor("protected")]);
    let new = snapshot(vec![
        class("p.A", "public", &["final"]),
        constructor("protected"),
    ]);
    assert_eq!(reported(&run(&ClassFinalAdded, &old, &new)), ["p.A"]);
}

#[test]
fn a_class_with_only_a_private_constructor_that_gains_final_is_not_reported() {
    let old = snapshot(vec![class("p.A", "public", &[]), constructor("private")]);
    let new = snapshot(vec![
        class("p.A", "public", &["final"]),
        constructor("private"),
    ]);
    assert!(run(&ClassFinalAdded, &old, &new).is_empty());
    assert!(run_all(&old, &new).is_empty());
}

#[test]
fn a_class_with_no_documented_constructor_that_gains_final_is_not_reported() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![class("p.A", "public", &["final"])]);
    assert!(run(&ClassFinalAdded, &old, &new).is_empty());
    assert!(run_all(&old, &new).is_empty());
}

#[test]
fn a_class_that_gains_final_is_reported_by_the_complete_comparison() {
    let old = snapshot(vec![class("p.A", "public", &[]), constructor("public")]);
    let new = snapshot(vec![
        class("p.A", "public", &["final"]),
        constructor("public"),
    ]);
    assert!(
        run_all(&old, &new)
            .iter()
            .any(|(rule, symbol)| rule == "CLASS_FINAL_ADDED" && symbol == "p.A")
    );
}

#[test]
fn a_type_that_changes_kind_reports_the_old_and_new_kind() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![sym("p.A", "interface", "public", None, &[])]);
    let found = run(&ClassKindChanged, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::DeclarationKindChanged);
    assert_eq!(facts.name, "A");
    assert_eq!(facts.before.as_deref(), Some("class"));
    assert_eq!(facts.after.as_deref(), Some("interface"));
}

#[test]
fn a_class_that_gains_abstract_reports_the_modifier() {
    let old = snapshot(vec![class("p.A", "public", &[])]);
    let new = snapshot(vec![class("p.A", "public", &["abstract"])]);
    let found = run(&ClassAbstractAdded, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::ModifierAdded);
    assert_eq!(facts.modifier.as_deref(), Some("abstract"));
    assert_eq!(facts.kind, "class");
    assert_eq!(facts.name, "A");
}

#[test]
fn a_class_that_gains_final_reports_the_modifier() {
    let old = snapshot(vec![class("p.A", "public", &[]), constructor("public")]);
    let new = snapshot(vec![
        class("p.A", "public", &["final"]),
        constructor("public"),
    ]);
    let found = run(&ClassFinalAdded, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.code, Code::ModifierAdded);
    assert_eq!(facts.modifier.as_deref(), Some("final"));
    assert_eq!(facts.name, "A");
}

#[test]
fn a_finding_carries_the_package_and_namespace_of_its_symbol() {
    let old = snapshot_in("com.acme", vec![class("com.acme.A", "public", &[])]);
    let new = snapshot_in(
        "com.acme",
        vec![class("com.acme.A", "public", &["abstract"])],
    );
    let found = run(&ClassAbstractAdded, &old, &new);
    let facts = &found[0].facts;
    assert_eq!(facts.package.as_deref(), Some("com.acme"));
    assert_eq!(facts.namespace.as_deref(), Some("com.acme"));
}

/// A public type `p.K` of the given kind, with a constructor and, for an enum, its members.
fn kinded(kind: &str, java_kind: Option<&str>, members: &[(&str, &str)]) -> Snapshot {
    let mut container = sym("p.K", kind, "public", None, &[]);
    if let Some(word) = java_kind {
        container["ext"] = serde_json::json!({ "java_kind": word });
    }
    let mut out = vec![container];
    out.extend(
        members
            .iter()
            .map(|(id, kind)| sym(&format!("p.K{id}"), kind, "public", Some("p.K"), &[])),
    );
    snapshot(out)
}

#[test]
fn a_class_that_becomes_an_interface_or_an_enum_is_reported_once_without_its_constructor() {
    let class = kinded("class", None, &[("#<init>()", "constructor")]);
    for kind in ["interface", "enum"] {
        let new = kinded(kind, None, &[]);
        assert_eq!(
            run_all(&class, &new),
            [("CLASS_KIND_CHANGED".to_string(), "p.K".to_string())],
            "{kind}"
        );
    }
}

#[test]
fn an_enum_that_becomes_a_class_is_reported_once_without_its_generated_members() {
    let members = [
        ("#values()", "method"),
        ("#valueOf(java.lang.String)", "method"),
        ("#A", "enum_case"),
    ];
    let old = kinded("enum", None, &members);
    let new = kinded("class", None, &[]);
    assert_eq!(
        run_all(&old, &new),
        [("CLASS_KIND_CHANGED".to_string(), "p.K".to_string())]
    );
}

#[test]
fn a_class_that_becomes_a_record_is_reported_as_a_kind_change_without_its_final_or_constructor() {
    let old = kinded("class", Some("class"), &[("#<init>()", "constructor")]);
    let mut new = kinded("class", Some("record"), &[("#<init>(int)", "constructor")]);
    new.symbols[0].modifiers.push("final".into());
    let found = run(&ClassKindChanged, &old, &new);
    assert_eq!(reported(&found), ["p.K"]);
    let facts = &found[0].facts;
    assert_eq!(facts.before.as_deref(), Some("class"));
    assert_eq!(facts.after.as_deref(), Some("record"));
    assert_eq!(
        run_all(&old, &new),
        [("CLASS_KIND_CHANGED".to_string(), "p.K".to_string())]
    );
}

#[test]
fn a_class_that_keeps_its_kind_still_reports_a_removed_constructor_and_a_gained_final() {
    let old = kinded("class", Some("class"), &[("#<init>()", "constructor")]);
    let mut new = kinded("class", Some("class"), &[]);
    new.symbols[0].modifiers.push("final".into());
    let rows: Vec<String> = run_all(&old, &new)
        .into_iter()
        .map(|(rule, _)| rule)
        .collect();
    assert_eq!(
        rows,
        ["CLASS_FINAL_ADDED", "CONSTRUCTOR_DECLARATION_REMOVED"]
    );
}
