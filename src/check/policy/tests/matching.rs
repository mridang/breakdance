//! Glob matching, package prefixes and the allow-hint text.

use crate::check::policy::{Policy, glob::glob_match};

#[test]
fn globs_match_whole_strings_with_wildcards() {
    assert!(glob_match("a*c", "abc"));
    assert!(glob_match("a*c", "ac"));
    assert!(glob_match("*", ""));
    assert!(glob_match("a*b*c", "aXbYc"));
    assert!(!glob_match("a*c", "abd"));
    assert!(!glob_match("abc", "abcd"));
}

#[test]
fn package_prefixes_and_decorations_are_matched() {
    let p = Policy::parse("[policy]\nallow_external = [\"google.golang.org/grpc\", \"dep.*\"]")
        .unwrap();
    assert!(p.allows(
        Some("google.golang.org/grpc.ClientConn"),
        "*grpc.ClientConn"
    ));
    assert!(p.allows(None, "*dep.Headers"));
    assert!(p.allows(None, "dep.List<X>"));
}

#[test]
fn hints_are_toml_ready_package_globs() {
    assert_eq!(
        Policy::allow_hint(None, "dep::Headers"),
        "allow_external = [\"dep::*\"]"
    );
    assert_eq!(
        Policy::allow_hint(None, "Psr\\Http\\Message\\ResponseInterface"),
        "allow_external = [\"Psr\\\\Http\\\\Message\\\\*\"]"
    );
    assert_eq!(
        Policy::allow_hint(None, "Headers"),
        "allow_external = [\"Headers\"]"
    );
}
