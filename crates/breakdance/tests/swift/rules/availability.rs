//! The availability rule: a symbol is offered on fewer platform versions than before.

use crate::common::{doc_findings, render_module, render_page};
use serde_json::json;

/// `func f()` with the platforms `platforms`, each `(name, introducedAt)` or an unavailable one.
fn function(platforms: &[(&str, Option<&str>)]) -> Vec<String> {
    let entries: Vec<serde_json::Value> = platforms
        .iter()
        .map(|(name, version)| match version {
            Some(version) => json!({"name": name, "introducedAt": version}),
            None => json!({"name": name, "unavailable": true}),
        })
        .collect();
    vec![
        render_module(),
        render_page(
            &["f()"],
            "Function",
            &[
                ("keyword", "func"),
                ("text", " "),
                ("identifier", "f"),
                ("text", "()"),
            ],
            json!({"platforms": entries}),
        ),
    ]
}

fn rows(old: &[String], new: &[String]) -> Vec<(&'static str, String)> {
    doc_findings(old, new)
        .into_iter()
        .map(|f| (f.rule, f.message))
        .collect()
}

#[test]
fn a_later_start_version_gives_one_finding() {
    let found = rows(
        &function(&[("macOS", Some("14.0"))]),
        &function(&[("macOS", Some("15.0"))]),
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "AVAILABILITY_RAISED");
    assert_eq!(
        found[0].1,
        "The function f changed from macOS 14.0 to macOS 15.0. Some outside code can no longer use it as before."
    );
}

#[test]
fn a_later_minor_or_patch_version_gives_one_finding() {
    let found = rows(
        &function(&[("macOS", Some("14.0"))]),
        &function(&[("macOS", Some("14.2"))]),
    );
    assert_eq!(found.len(), 1, "{found:?}");
    let found = rows(
        &function(&[("macOS", Some("14.2"))]),
        &function(&[("macOS", Some("14.2.1"))]),
    );
    assert_eq!(found.len(), 1, "{found:?}");
}

#[test]
fn a_platform_that_becomes_unavailable_gives_one_finding() {
    let found = rows(
        &function(&[("iOS", Some("17.0"))]),
        &function(&[("iOS", None)]),
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].1.contains("iOS unavailable"), "{found:?}");
}

#[test]
fn a_platform_that_is_no_longer_offered_gives_one_finding() {
    let old = function(&[("macOS", Some("14.0")), ("iOS", Some("17.0"))]);
    let found = rows(&old, &function(&[("macOS", Some("14.0"))]));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].1.contains("not offered on iOS"), "{found:?}");
}

#[test]
fn an_earlier_start_version_or_a_new_platform_gives_no_finding() {
    let old = function(&[("macOS", Some("14.0"))]);
    assert!(rows(&old, &function(&[("macOS", Some("13.0"))])).is_empty());
    assert!(
        rows(
            &old,
            &function(&[("macOS", Some("14.0")), ("iOS", Some("17.0"))])
        )
        .is_empty()
    );
    assert!(rows(&old, &old).is_empty());
}
