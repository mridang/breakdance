//! TypeScript rule tests: a type alias whose aliased type text changed.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use super_ast::languages::typescript::rules::*;
use super_ast::model::Kind;

fn alias(name: &str, text: &str) -> super_ast::model::Symbol {
    let mut s = member(None, name, Kind::TypeAlias);
    s.ty = Some(super_ast::model::TypeRef::text(text));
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
        "Phase aliased type changed: \"verify\" -> \"verify\" | \"publish\""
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
