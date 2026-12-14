//! Rule tests for `export_name_changed`: each case runs the rule on two snapshots and checks its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;
use serde_json::json;

#[test]
fn a_function_whose_exported_name_changes_is_breaking() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::leaks")
        .ext
        .insert("exported_name".into(), json!(["leaks"]));
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::leaks")
        .ext
        .insert("exported_name".into(), json!(["leaks_v2"]));
    let found = run("EXPORT_NAME_CHANGED", &old, &new);
    assert_one(
        &found,
        "EXPORT_NAME_CHANGED",
        "sample_api::leaks",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "declaration.renamed"),
            ("kind", "function"),
            ("name", "leaks"),
            ("before", "leaks"),
            ("after", "leaks_v2"),
        ],
    );
}

#[test]
fn a_function_whose_exported_name_disappears_is_breaking() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::leaks")
        .ext
        .insert("exported_name".into(), json!(["leaks"]));
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::leaks")
        .ext
        .insert("exported_name".into(), json!([]));
    let found = run("EXPORT_NAME_CHANGED", &old, &new);
    assert_one(
        &found,
        "EXPORT_NAME_CHANGED",
        "sample_api::leaks",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "declaration.removed"),
            ("kind", "function"),
            ("name", "leaks"),
            ("before", "leaks"),
            ("after", "(none)"),
        ],
    );
}
