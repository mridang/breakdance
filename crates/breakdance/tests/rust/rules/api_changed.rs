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
