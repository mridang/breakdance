//! Rule tests for `trait_no_longer_dyn_compatible`: each case runs the rule on two snapshots and
//! checks its findings.

use crate::common::*;
use serde_json::json;
use breakdance::ir::rule::Severity;

#[test]
fn a_trait_losing_dyn_compatibility_is_breaking() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::Shape")
        .ext
        .insert("dyn_compatible".into(), json!(true));
    let new = sample();
    let found = run("TRAIT_DYN_REMOVED", &old, &new);
    assert_one(
        &found,
        "TRAIT_DYN_REMOVED",
        "sample_api::Shape",
        Severity::Breaking,
    );
}
