//! Rule tests for `type_lifetime_params_changed`: each case runs the rule on two snapshots and
//! checks its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;
use breakdance::model::TypeParam;

/// A lifetime parameter named `name`, with no bounds and no default.
fn lifetime(name: &str) -> TypeParam {
    TypeParam {
        name: name.into(),
        bounds: vec![],
        variance: None,
        default: None,
    }
}

#[test]
fn a_struct_that_gains_a_lifetime_parameter_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::shapes::Point")
        .type_params
        .push(lifetime("'a"));
    let found = run("TYPE_LIFETIME_PARAMS_CHANGED", &old, &new);
    assert_one(
        &found,
        "TYPE_LIFETIME_PARAMS_CHANGED",
        "sample_api::shapes::Point",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "type.generics-changed"),
            ("kind", "struct"),
            ("name", "Point"),
            ("before", "0"),
            ("after", "1"),
        ],
    );
    assert_eq!(
        found[0].message,
        "The generic parameters of the struct Point changed from 0 to 1. Code that uses the old form fails."
    );
}

#[test]
fn a_renamed_lifetime_parameter_keeps_its_count_and_is_not_reported() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::shapes::Point")
        .type_params
        .push(lifetime("'a"));
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::shapes::Point").type_params = vec![lifetime("'c")];
    assert!(run("TYPE_LIFETIME_PARAMS_CHANGED", &old, &new).is_empty());
}
