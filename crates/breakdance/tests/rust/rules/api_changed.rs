//! Rule tests for `API_CHANGED` on Rust: each case reads the rustdoc pages of the `changes` fixture
//! crate before and after a change and checks what the complete comparison reports.

use crate::common::*;

#[test]
fn a_method_that_gains_a_default_body_is_not_reported() {
    let findings = changes();
    assert!(found(&findings, "API_CHANGED", "fx::DefaultAdded::m").is_empty());
}

#[test]
fn a_struct_that_stops_being_non_exhaustive_is_not_reported() {
    let findings = changes();
    assert!(found(&findings, "API_CHANGED", "fx::NonExhRemoved").is_empty());
}

#[test]
fn the_compatible_changes_leave_no_breaking_finding_for_their_symbols() {
    let findings = changes();
    for symbol in [
        "fx::DefaultAdded::m",
        "fx::NonExhRemoved",
        "fx::DefaultAdded",
    ] {
        assert!(
            !findings
                .iter()
                .any(|f| f.symbol == symbol
                    && f.severity == breakdance::ir::rule::Severity::Breaking),
            "{symbol} is reported as breaking"
        );
    }
}

#[test]
fn a_const_that_becomes_a_static_is_reported_once() {
    let findings = compat();
    let rows: Vec<_> = findings.iter().filter(|f| f.symbol == "cx::FLIP").collect();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(
        rows[0].message,
        "FLIP changed kind from constant to variable. Code that relies on the old kind fails."
    );
}

#[test]
fn a_static_that_becomes_a_const_is_reported_once() {
    let findings = compat();
    let rows: Vec<_> = findings
        .iter()
        .filter(|f| f.symbol == "cx::REVERSE")
        .collect();
    assert_eq!(rows.len(), 1, "{rows:?}");
}

#[test]
fn a_const_whose_value_changes_is_still_reviewed() {
    let findings = compat();
    assert_eq!(
        found(&findings, "CONSTANT_VALUE_REVIEW", "cx::BUMP").len(),
        1,
        "{findings:?}"
    );
}

#[test]
fn a_function_that_drops_an_unused_lifetime_parameter_is_not_reported() {
    let findings = compat();
    assert!(
        !findings.iter().any(|f| f.symbol == "cx::narrow_str"),
        "{findings:?}"
    );
}

#[test]
fn a_function_that_drops_a_lifetime_and_gains_a_type_parameter_is_still_reported() {
    let findings = compat();
    assert_eq!(
        found(&findings, "API_CHANGED", "cx::lifetime_and_type").len(),
        1,
        "{findings:?}"
    );
}

#[test]
fn a_method_that_relaxes_its_receiver_from_mut_to_shared_is_not_reported() {
    let findings = compat();
    assert!(
        !findings.iter().any(|f| f.symbol == "cx::RecvM::m"),
        "{findings:?}"
    );
}

#[test]
fn a_method_that_tightens_its_receiver_from_shared_to_mut_is_still_reported() {
    let findings = compat();
    assert_eq!(
        found(
            &findings,
            "INHERENT_METHOD_RECEIVER_CHANGED",
            "cx::RecvB::m"
        )
        .len(),
        1,
        "{findings:?}"
    );
}

#[test]
fn a_trait_method_that_relaxes_its_receiver_is_still_reported() {
    let findings = compat();
    assert_eq!(
        found(&findings, "TRAIT_METHOD_RECEIVER_CHANGED", "cx::Recv::rm").len(),
        1,
        "{findings:?}"
    );
}

#[test]
fn a_trait_that_becomes_unsafe_says_that_safe_implementations_fail() {
    let findings = compat();
    let rows: Vec<_> = findings.iter().filter(|f| f.symbol == "cx::UT").collect();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(
        rows[0].message,
        "The trait UT is now unsafe. Existing safe implementations of it fail."
    );
}

#[test]
fn a_struct_whose_type_parameter_is_renamed_is_not_reported() {
    let findings = compat();
    assert!(
        !findings.iter().any(|f| f.symbol.starts_with("cx::GS")),
        "{findings:?}"
    );
}

#[test]
fn a_struct_whose_field_type_really_changes_is_still_reported() {
    let findings = compat();
    assert_eq!(
        found(&findings, "MEMBER_TYPE_CHANGED", "cx::GT.0").len(),
        1,
        "{findings:?}"
    );
}

#[test]
fn a_constant_whose_expression_has_the_same_value_is_not_reported() {
    let findings = compat();
    assert!(
        !findings.iter().any(|f| f.symbol == "cx::SIX"),
        "{findings:?}"
    );
}

#[test]
fn a_constant_whose_literal_value_changes_is_still_reviewed() {
    let findings = compat();
    assert_eq!(
        found(&findings, "CONSTANT_VALUE_REVIEW", "cx::SEVEN").len(),
        1,
        "{findings:?}"
    );
}

#[test]
fn a_constant_whose_expression_evaluates_to_another_value_is_still_reviewed() {
    let findings = compat();
    assert_eq!(
        found(&findings, "CONSTANT_VALUE_REVIEW", "cx::EXPR").len(),
        1,
        "{findings:?}"
    );
}

#[test]
fn a_struct_moved_into_a_module_and_re_exported_is_not_reported() {
    let findings = compat();
    assert!(
        !findings.iter().any(|f| f.symbol.contains("MovedS")),
        "{findings:?}"
    );
}

#[test]
fn a_struct_that_is_removed_is_still_reported() {
    let findings = compat();
    assert_eq!(
        found(&findings, "OBJECT_DECLARATION_REMOVED", "cx::GoneS").len(),
        1,
        "{findings:?}"
    );
}

#[test]
fn a_struct_moved_without_a_re_export_is_still_reported_as_removed() {
    let findings = compat();
    assert_eq!(
        found(&findings, "OBJECT_DECLARATION_REMOVED", "cx::MovedBare").len(),
        1,
        "{findings:?}"
    );
}

#[test]
fn a_type_alias_that_loses_its_parameter_is_reported_once() {
    let findings = compat();
    let rows: Vec<_> = findings.iter().filter(|f| f.symbol == "cx::AP").collect();
    assert_eq!(rows.len(), 1, "{rows:?}");
}

#[test]
fn a_type_alias_that_changes_its_target_is_reported_once() {
    let findings = compat();
    let rows: Vec<_> = findings.iter().filter(|f| f.symbol == "cx::AQ").collect();
    assert_eq!(rows.len(), 1, "{rows:?}");
}

#[test]
fn enum_discriminants_written_out_with_their_implicit_values_are_not_reported() {
    let findings = compat();
    for symbol in ["cx::Disc::A", "cx::Disc::B"] {
        assert!(
            found(&findings, "API_CHANGED", symbol).is_empty(),
            "{symbol}: {findings:?}"
        );
    }
}

#[test]
fn enum_discriminants_written_out_with_other_values_are_still_breaking() {
    let findings = compat();
    for symbol in ["cx::DiscShift::A", "cx::DiscShift::B"] {
        let found = found(&findings, "API_CHANGED", symbol);
        assert_eq!(found.len(), 1, "{symbol}: {findings:?}");
        assert_eq!(found[0].severity, breakdance::ir::rule::Severity::Breaking);
    }
}

#[test]
fn a_type_parameter_that_relaxes_sized_is_not_reported() {
    let findings = compat();
    assert!(
        !findings.iter().any(|f| f.symbol == "cx::unsz"),
        "{findings:?}"
    );
}

#[test]
fn a_type_parameter_that_restores_the_sized_bound_is_still_reported() {
    let findings = compat();
    assert_eq!(
        found(&findings, "API_CHANGED", "cx::resized").len(),
        1,
        "{findings:?}"
    );
}
