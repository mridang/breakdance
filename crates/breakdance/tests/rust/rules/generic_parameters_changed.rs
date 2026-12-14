//! Rule tests for `generic_parameters_changed`: each case runs the rule on two snapshots and checks its findings.

use crate::common::*;
use breakdance::ir::rule::Severity;

#[test]
fn a_struct_gaining_a_required_type_parameter_is_breaking() {
    let old = sample();
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::shapes::Point")
        .type_params
        .push(breakdance::model::TypeParam {
            name: "U".into(),
            bounds: Vec::new(),
            variance: None,
            default: None,
        });
    let found = run("GENERIC_PARAMETERS_CHANGED", &old, &new);
    assert_one(
        &found,
        "GENERIC_PARAMETERS_CHANGED",
        "sample_api::shapes::Point",
        Severity::Breaking,
    );
    assert_facts(
        &found[0],
        &[
            ("change", "type.generics-changed"),
            ("kind", "struct"),
            ("name", "Point"),
            ("before", "T"),
            ("after", "T, U"),
        ],
    );
}
