//! Rule tests for `function_changed_abi`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use super_ast::ir::rule::Severity;

#[test]
fn removing_an_extern_abi_from_a_function_is_breaking() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::leaks")
        .modifiers
        .push("extern \"C\"".into());
    let new = sample();
    let found = run("FUNCTION_CHANGED_ABI", &old, &new);
    assert_one(
        &found,
        "FUNCTION_CHANGED_ABI",
        "sample_api::leaks",
        Severity::Breaking,
    );
    assert_eq!(
        found[0].message,
        "public function sample_api::leaks changed ABI: extern \"C\""
    );
}
