//! Unit tests for `names`, kept beside the code they check.

use super::*;

#[test]
/// A declared id is found, and an id that was never declared is not.
fn declared_ids_are_found() {
    let names = Names::new("a").with_declared(["a.B".to_string()]);
    assert!(names.is_declared("a.B"));
    assert!(!names.is_declared("a.C"));
}

#[test]
/// Declarations added in two steps are both kept.
fn with_declared_keeps_earlier_ids() {
    let names = Names::new("a")
        .with_declared(["a.B".to_string()])
        .with_declared(["a.C".to_string()]);
    assert!(names.is_declared("a.B"));
    assert!(names.is_declared("a.C"));
}

#[test]
/// A name is its own package's when it starts with the package and the separator.
fn is_own_requires_the_package_and_separator() {
    let names = Names::new("com.acme");
    assert!(names.is_own("com.acme.Foo", "."));
    assert!(!names.is_own("com.acmex.Foo", "."));
    assert!(!names.is_own("com.acme", "."));
}

#[test]
/// When the package is not known, no name is its own.
fn unknown_package_owns_no_name() {
    assert!(!Names::default().is_own("x.Y", "."));
}

#[test]
/// With the package itself counted, a module path names its own module as well as the packages
/// under it.
fn own_match_counts_the_package_itself_when_asked() {
    let names = Names::new("github.com/acme/tool").with_own_match(OwnMatch::UnderOrSelf);
    assert!(names.is_own("github.com/acme/tool", "/"));
    assert!(names.is_own("github.com/acme/tool/parse", "/"));
    assert!(!names.is_own("github.com/acme/toolkit", "/"));
}

#[test]
/// By default the package itself is not its own, only the names under it are.
fn own_match_excludes_the_package_itself_by_default() {
    let names = Names::new("github.com/acme/tool");
    assert!(!names.is_own("github.com/acme/tool", "/"));
    assert!(names.is_own("github.com/acme/tool/parse", "/"));
}

#[test]
/// A name resolves to the innermost enclosing declaration first.
fn resolve_prefers_the_innermost_namespace() {
    let names = Names::new("").with_declared(["a::b::X".to_string(), "a::X".to_string()]);
    assert_eq!(names.resolve("X", "a::b", "::").as_deref(), Some("a::b::X"));
}

#[test]
/// A name resolves outwards through the enclosing namespaces.
fn resolve_searches_outwards() {
    let names = Names::new("").with_declared(["a::X".to_string()]);
    assert_eq!(names.resolve("X", "a::c", "::").as_deref(), Some("a::X"));
}

#[test]
/// A top-level declaration is found from any namespace.
fn resolve_falls_back_to_the_top_level() {
    let names = Names::new("").with_declared(["X".to_string()]);
    assert_eq!(names.resolve("X", "a::b", "::").as_deref(), Some("X"));
}

#[test]
/// A name no candidate declares does not resolve.
fn resolve_returns_none_when_nothing_is_declared() {
    let names = Names::new("").with_declared(["a::X".to_string()]);
    assert_eq!(names.resolve("Y", "a", "::"), None);
}

#[test]
/// With bare names on, a bare name finds the declared id whose last part is that name.
fn bare_name_finds_the_declared_id() {
    let names = Names::new("")
        .with_declared(["lib.Foo".to_string()])
        .with_bare_names();
    assert_eq!(names.declared_id("Foo", ".").as_deref(), Some("lib.Foo"));
}

#[test]
/// By default a bare name finds only a declared id it matches exactly.
fn bare_name_is_not_matched_by_default() {
    let names = Names::new("").with_declared(["lib.Foo".to_string()]);
    assert_eq!(names.declared_id("Foo", "."), None);
}
