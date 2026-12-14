//! Rule tests for `function_marked_deprecated`: each case runs the rule on two snapshots and checks
//! its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_newly_deprecated_function_is_reported_for_review() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::generic").deprecated = deprecated();
    let found = run("FUNCTION_DEPRECATION_ADDED", &old, &new);
    assert_one(
        &found,
        "FUNCTION_DEPRECATION_ADDED",
        "sample_api::generic",
        Severity::Review,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "declaration.deprecated"),
            ("kind", "function"),
            ("name", "generic"),
        ],
    );
}
