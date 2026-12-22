//! TYPE_SUPERTYPE_REMOVED: a class no longer inherits from a base it had before.

use super::testing::{alias, base, class, member, package, run, run_all};
use breakdance::languages::python::rules::type_supertype_removed::*;
use breakdance::model::Kind;

fn with_base(text: &str) -> breakdance::model::Symbol {
    let mut c = class("pkg.C", "pkg");
    c.supertypes.push(base(text));
    c
}

#[test]
fn a_removed_base_is_one_finding_named_by_its_text() {
    let old = package(vec![with_base("ValueError")]);
    let new = package(vec![with_base("RuntimeError")]);
    let findings = run(&TypeSupertypeRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "pkg.C");
    assert_eq!(
        findings[0].message,
        "The class C no longer extends or implements ValueError. Code that uses it that way fails."
    );
}

#[test]
fn an_alias_to_a_different_target_is_a_removed_base() {
    let old = package(vec![
        alias("Error", "pkg", "builtins.ValueError"),
        with_base("Error"),
    ]);
    let new = package(vec![
        alias("Error", "pkg", "builtins.RuntimeError"),
        with_base("Error"),
    ]);
    let findings = run(&TypeSupertypeRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The class C no longer extends or implements builtins.ValueError. Code that uses it that way fails."
    );
}

#[test]
fn two_aliases_of_one_target_are_the_same_base() {
    let old = package(vec![
        alias("Error", "pkg", "builtins.ValueError"),
        with_base("Error"),
    ]);
    let new = package(vec![
        alias("Other", "pkg", "builtins.ValueError"),
        with_base("Other"),
    ]);
    assert!(run(&TypeSupertypeRemoved, &old, &new).is_empty());
}

#[test]
fn an_added_base_gives_no_finding() {
    let old = package(vec![with_base("ValueError")]);
    let mut both = with_base("ValueError");
    both.supertypes.push(base("TypeError"));
    let new = package(vec![both]);
    assert!(run(&TypeSupertypeRemoved, &old, &new).is_empty());
}

#[test]
fn a_removed_base_is_the_before_value_of_a_parent_removed_finding() {
    let old = package(vec![with_base("ValueError")]);
    let new = package(vec![class("pkg.C", "pkg")]);
    let findings = run(&TypeSupertypeRemoved, &old, &new);
    let facts = &findings[0].facts;
    assert_eq!(facts.code, breakdance::ir::taxonomy::Code::ParentRemoved);
    assert_eq!(facts.before.as_deref(), Some("ValueError"));
    assert_eq!(facts.kind, "class");
    assert_eq!(facts.name, "C");
}

#[test]
fn a_base_replaced_by_a_builtin_subclass_of_it_gives_no_finding() {
    let old = package(vec![with_base("Exception")]);
    let new = package(vec![with_base("ValueError")]);
    assert!(run(&TypeSupertypeRemoved, &old, &new).is_empty());
    assert!(run_all(&old, &new).is_empty());
}

#[test]
fn a_base_replaced_by_a_subclass_one_level_down_gives_no_finding() {
    let old = package(vec![with_base("Exception")]);
    let new = package(vec![with_base("FileNotFoundError")]);
    assert!(run(&TypeSupertypeRemoved, &old, &new).is_empty());
}

#[test]
fn a_base_replaced_by_a_documented_subclass_of_it_gives_no_finding() {
    let mut child = class("pkg.Child", "pkg");
    child.supertypes.push(base("Parent"));
    let family = |bases: &str| {
        let mut c = class("pkg.C", "pkg");
        c.supertypes.push(base(bases));
        package(vec![class("pkg.Parent", "pkg"), child.clone(), c])
    };
    assert!(run(&TypeSupertypeRemoved, &family("Parent"), &family("Child")).is_empty());
    assert!(run_all(&family("Parent"), &family("Child")).is_empty());
}

#[test]
fn a_base_replaced_by_its_own_ancestor_is_still_one_finding() {
    let old = package(vec![with_base("ValueError")]);
    let new = package(vec![with_base("Exception")]);
    assert_eq!(run(&TypeSupertypeRemoved, &old, &new).len(), 1);
    assert_eq!(
        run_all(&old, &new),
        [("TYPE_SUPERTYPE_REMOVED".to_string(), "pkg.C".to_string())]
    );
}

#[test]
fn a_base_replaced_by_an_unrelated_class_is_still_one_finding() {
    let old = package(vec![with_base("ValueError")]);
    let new = package(vec![with_base("OSError")]);
    assert_eq!(run(&TypeSupertypeRemoved, &old, &new).len(), 1);
}

fn heir(id: &str, bases: &[&str]) -> breakdance::model::Symbol {
    let mut c = class(id, "pkg");
    c.supertypes = bases.iter().map(|text| base(text)).collect();
    c
}

fn method(owner: &str, name: &str, origin: Option<&str>) -> breakdance::model::Symbol {
    let mut m = member(&format!("{owner}.{name}"), Kind::Method, owner);
    m.ext.extend(origin.map(|origin| {
        (
            "inherited_from".to_string(),
            serde_json::Value::from(origin),
        )
    }));
    m
}

fn found(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    rows.iter()
        .map(|(rule, symbol)| (rule.to_string(), symbol.to_string()))
        .collect()
}

#[test]
fn a_member_that_goes_with_a_dropped_base_is_only_the_parent_row() {
    let parent = vec![heir("pkg.Base", &[]), method("pkg.Base", "run", None)];
    let old = package(
        [
            parent.clone(),
            vec![
                heir("pkg.C", &["pkg.Base"]),
                method("pkg.C", "run", Some("pkg.Base.run")),
            ],
        ]
        .concat(),
    );
    let new = package([parent, vec![heir("pkg.C", &[])]].concat());
    assert_eq!(
        run_all(&old, &new),
        found(&[("TYPE_SUPERTYPE_REMOVED", "pkg.C")])
    );
}

#[test]
fn a_member_of_the_class_itself_is_still_removed_when_its_base_goes() {
    let old = package(vec![
        heir("pkg.Base", &[]),
        heir("pkg.C", &["pkg.Base"]),
        method("pkg.C", "own", None),
    ]);
    let new = package(vec![heir("pkg.Base", &[]), heir("pkg.C", &[])]);
    assert_eq!(
        run_all(&old, &new),
        found(&[
            ("OBJECT_DECLARATION_REMOVED", "pkg.C.own"),
            ("TYPE_SUPERTYPE_REMOVED", "pkg.C"),
        ])
    );
}

#[test]
fn a_member_lost_two_levels_up_is_only_the_parent_row_of_the_class_that_dropped_it() {
    let shared = vec![
        heir("pkg.A", &[]),
        method("pkg.A", "run", None),
        heir("pkg.C", &["pkg.B"]),
    ];
    let old = package(
        [
            shared.clone(),
            vec![
                heir("pkg.B", &["pkg.A"]),
                method("pkg.B", "run", Some("pkg.A.run")),
                method("pkg.C", "run", Some("pkg.A.run")),
            ],
        ]
        .concat(),
    );
    let new = package([shared, vec![heir("pkg.B", &[])]].concat());
    assert_eq!(
        run_all(&old, &new),
        found(&[("TYPE_SUPERTYPE_REMOVED", "pkg.B")])
    );
}
