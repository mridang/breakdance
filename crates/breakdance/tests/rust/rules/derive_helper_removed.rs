//! Rule tests for `derive_helper_removed`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use breakdance::ir::rule::Severity;
use breakdance::model::{Kind, Snapshot};
use serde_json::json;

/// The sample with a macro `mk!` that no sample page declares, given the derive helpers it has.
fn with_macro(helpers: serde_json::Value) -> Snapshot {
    let mut snap = sample();
    add_like(
        &mut snap,
        "sample_api::leaks",
        "sample_api::mk!",
        "sample_api",
    );
    let mac = symbol_mut(&mut snap, "sample_api::mk!");
    mac.kind = Kind::Macro;
    mac.ext.insert("derive_helpers".into(), helpers);
    snap
}

#[test]
fn a_macro_losing_a_derive_helper_is_breaking() {
    let old = with_macro(json!(["helper"]));
    let new = with_macro(json!([]));
    let found = run("DERIVE_HELPER_REMOVED", &old, &new);
    assert_one(
        &found,
        "DERIVE_HELPER_REMOVED",
        "sample_api::mk!",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "declaration.removed"),
            ("kind", "derive helper"),
            ("name", "helper"),
            ("owner", "sample_api::mk!"),
        ],
    );
}
