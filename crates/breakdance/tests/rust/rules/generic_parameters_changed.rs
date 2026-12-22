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

#[test]
fn a_const_parameter_changing_its_type_is_breaking() {
    let findings = changes();
    let hits = found(&findings, "GENERIC_PARAMETERS_CHANGED", "fx::G7");
    assert_eq!(hits.len(), 1, "{findings:?}");
    assert_eq!(hits[0].severity, Severity::Breaking);
    assert_facts(
        hits[0],
        &[
            ("change", "type.generics-changed"),
            ("kind", "struct"),
            ("name", "G7"),
            ("before", "const N: usize"),
            ("after", "const N: u8"),
        ],
    );
}
