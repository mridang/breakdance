//! Rule tests for `visibility_narrowed`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_public_function_made_crate_only_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::leaks").visibility = breakdance::model::Visibility::Internal;
    let found = run("OBJECT_VISIBILITY_NARROWED", &old, &new);
    assert_one(
        &found,
        "OBJECT_VISIBILITY_NARROWED",
        "sample_api::leaks",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "access.reduced"),
            ("kind", "function"),
            ("name", "leaks"),
            ("before", "pub"),
            ("after", "pub(crate)"),
        ],
    );
}
