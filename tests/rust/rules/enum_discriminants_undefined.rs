//! Rule tests for `enum_discriminants_undefined`: each case runs the rule on two snapshots and
//! checks its findings.

use crate::common::*;
use super_ast::ir::rule::Severity;

#[test]
fn a_fieldless_enum_that_gains_a_drop_impl_loses_defined_discriminants() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::Repr")
        .supertypes
        .push(implements("Drop"));
    let found = run("ENUM_DISCRIMINANTS_UNDEFINED", &old, &new);
    assert_one(
        &found,
        "ENUM_DISCRIMINANTS_UNDEFINED",
        "sample_api::Repr",
        Severity::Breaking,
    );
}

#[test]
fn a_fieldless_enum_whose_variant_gains_a_field_loses_defined_discriminants() {
    let old = sample();
    let mut new = old.clone();
    add_like(
        &mut new,
        "sample_api::shapes::Kind::B.0",
        "sample_api::Repr::X.0",
        "sample_api::Repr::X",
    );
    let found = run("ENUM_DISCRIMINANTS_UNDEFINED", &old, &new);
    assert_one(
        &found,
        "ENUM_DISCRIMINANTS_UNDEFINED",
        "sample_api::Repr",
        Severity::Breaking,
    );
}

#[test]
fn an_enum_whose_discriminants_were_already_undefined_is_not_reported() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::shapes::Kind")
        .supertypes
        .push(implements("Drop"));
    assert!(run("ENUM_DISCRIMINANTS_UNDEFINED", &old, &new).is_empty());
}
