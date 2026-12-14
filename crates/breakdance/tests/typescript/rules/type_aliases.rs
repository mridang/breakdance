//! TypeScript rule tests: a type alias whose aliased type text changed.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use breakdance::languages::typescript::rules::*;
use breakdance::model::Kind;

fn alias(name: &str, text: &str) -> breakdance::model::Symbol {
    let mut s = member(None, name, Kind::TypeAlias);
    s.ty = Some(breakdance::model::TypeRef::text(text));
    s
}

#[test]
fn an_alias_that_widens_is_reported_with_the_old_and_new_text() {
    let old = snapshot(vec![alias("Phase", "\"verify\"")]);
    let new = snapshot(vec![alias("Phase", "\"verify\" | \"publish\"")]);
    let findings = run(&TypeAliasChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The type of the type_alias Phase changed from \"verify\" to \"verify\" | \"publish\". Code that expects \"verify\" fails."
    );
    assert_eq!(findings[0].facts.code, Code::TypeChanged);
    assert_eq!(findings[0].facts.name, "Phase");
    assert_eq!(findings[0].facts.before.as_deref(), Some("\"verify\""));
    assert_eq!(
        findings[0].facts.after.as_deref(),
        Some("\"verify\" | \"publish\"")
    );
}

#[test]
fn an_alias_that_narrows_is_reported() {
    let old = snapshot(vec![alias("Phase", "\"verify\" | \"prepare\"")]);
    let new = snapshot(vec![alias("Phase", "\"verify\"")]);
    assert_eq!(run(&TypeAliasChanged, &old, &new).len(), 1);
}

#[test]
fn an_unchanged_alias_is_not_reported() {
    let old = snapshot(vec![alias("Phase", "\"verify\"")]);
    let new = snapshot(vec![alias("Phase", "\"verify\"")]);
    assert!(run(&TypeAliasChanged, &old, &new).is_empty());
}
