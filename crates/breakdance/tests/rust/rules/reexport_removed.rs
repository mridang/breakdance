//! Rule tests for `reexport_removed`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_re_export_name_removed_from_an_item_is_breaking() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::shapes::Point")
        .ext
        .insert(
            "reexported_as".into(),
            serde_json::json!(["sample_api::shapes::Sq"]),
        );
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::shapes::Point")
        .ext
        .insert("reexported_as".into(), serde_json::json!([]));
    let found = run("REEXPORT_REMOVED", &old, &new);
    assert_one(
        &found,
        "REEXPORT_REMOVED",
        "sample_api::shapes::Point",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "declaration.removed"),
            ("kind", "re-export"),
            ("name", "sample_api::shapes::Sq"),
            ("owner", "sample_api::shapes::Point"),
        ],
    );
    assert_eq!(
        found[0].message,
        "The re-export sample_api::shapes::Sq was removed. Code that uses it fails."
    );
}

#[test]
fn a_re_export_name_kept_is_not_reported() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::shapes::Point")
        .ext
        .insert(
            "reexported_as".into(),
            serde_json::json!(["sample_api::shapes::Sq"]),
        );
    let new = old.clone();
    assert!(run("REEXPORT_REMOVED", &old, &new).is_empty());
}

#[test]
fn a_re_export_that_becomes_inline_is_not_reported() {
    let findings = compat();
    assert!(
        found(&findings, "REEXPORT_REMOVED", "cx::nb::inl::Item").is_empty(),
        "{findings:?}"
    );
    assert!(
        !findings.iter().any(|f| f.symbol == "cx::nb::Item"),
        "{findings:?}"
    );
}

#[test]
fn a_re_export_that_is_removed_next_to_an_inlined_one_is_still_breaking() {
    let findings = compat();
    let found = found(&findings, "REEXPORT_REMOVED", "cx::nb::inl::Dropped");
    assert_eq!(found.len(), 1, "{findings:?}");
    assert_eq!(found[0].severity, Severity::Breaking);
}

#[test]
fn named_re_exports_replaced_by_a_glob_of_the_same_module_are_not_reported() {
    let findings = compat();
    assert!(
        found(&findings, "REEXPORT_REMOVED", "cx::nb2::gl::G1").is_empty(),
        "{findings:?}"
    );
    assert!(
        found(&findings, "REEXPORT_REMOVED", "cx::nb2::gl::G2").is_empty(),
        "{findings:?}"
    );
}

#[test]
fn a_glob_that_no_longer_covers_a_name_still_reports_its_removal() {
    let findings = compat();
    assert_eq!(
        found(&findings, "OBJECT_DECLARATION_REMOVED", "cx::nb2::gl3::H2").len(),
        1,
        "{findings:?}"
    );
    assert!(
        found(&findings, "REEXPORT_REMOVED", "cx::nb2::gl3::H1").is_empty(),
        "{findings:?}"
    );
}
