//! Rule tests for `enum_discriminant_changed`: each case runs the rule on two snapshots and checks
//! its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_variant_whose_explicit_discriminant_changes_value_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::Repr::Y").value = Some("3".into());
    let found = run("ENUM_DISCRIMINANT_CHANGED", &old, &new);
    assert_one(
        &found,
        "ENUM_DISCRIMINANT_CHANGED",
        "sample_api::Repr::Y",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "value.changed"),
            ("kind", "enum_case"),
            ("name", "Y"),
            ("owner", "sample_api::Repr"),
            ("before", "2"),
            ("after", "3"),
        ],
    );
    assert_eq!(
        found[0].message,
        "The value of the enum_case Y changed from 2 to 3. Programs behave differently."
    );
}

#[test]
fn a_discriminant_written_in_another_form_with_the_same_value_is_not_reported() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::Repr::Y").value = Some("0x2".into());
    assert!(run("ENUM_DISCRIMINANT_CHANGED", &old, &new).is_empty());
}

#[test]
fn an_enum_whose_discriminants_are_unchanged_is_not_reported() {
    let old = sample();
    let new = old.clone();
    assert!(run("ENUM_DISCRIMINANT_CHANGED", &old, &new).is_empty());
}
