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
        "public sample_api::shapes::Point is no longer re-exported as sample_api::shapes::Sq"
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
