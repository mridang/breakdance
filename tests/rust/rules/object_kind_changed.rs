//! Rule tests for `type_kind_changed`: each case runs the rule on two snapshots and checks its
//! findings.

use crate::common::*;
use super_ast::ir::rule::Severity;

#[test]
fn a_struct_becoming_an_enum_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::shapes::Point").kind = super_ast::model::Kind::Enum;
    let found = run("OBJECT_KIND_CHANGED", &old, &new);
    assert_one(
        &found,
        "OBJECT_KIND_CHANGED",
        "sample_api::shapes::Point",
        Severity::Breaking,
    );
}
