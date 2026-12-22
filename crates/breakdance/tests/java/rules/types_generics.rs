//! Type parameters that are renamed, loosened, tightened or reordered.

use super::builders::*;
use super::support::*;
use breakdance::model::Snapshot;

const NUM: &[&str] = &["java.lang.Number"];

fn generic(params: &[(&str, &[&str])]) -> Snapshot {
    snapshot(vec![with_generics(
        sym("p.B", "class", "public", None, &[]),
        params,
    )])
}

fn rows(old: &Snapshot, new: &Snapshot) -> Vec<String> {
    run_all(old, new).into_iter().map(|(_, s)| s).collect()
}

#[test]
fn a_renamed_type_parameter_is_not_reported() {
    assert!(rows(&generic(&[("T", &[])]), &generic(&[("E", &[])])).is_empty());
}

#[test]
fn a_renamed_type_parameter_keeps_its_members_unreported() {
    let boxed = |name: &str| {
        let c = with_generics(sym("p.B", "class", "public", None, &[]), &[(name, &[])]);
        let m = with_signature(
            sym(
                "p.B#put(java.lang.Object)",
                "method",
                "public",
                Some("p.B"),
                &[],
            ),
            &[name],
            Some(name),
            &[],
        );
        snapshot(vec![c, m])
    };
    assert!(rows(&boxed("T"), &boxed("E")).is_empty());
}

#[test]
fn a_removed_bound_is_not_reported() {
    assert!(rows(&generic(&[("T", NUM)]), &generic(&[("T", &[])])).is_empty());
}

#[test]
fn a_tightened_bound_is_reported() {
    assert_eq!(
        rows(&generic(&[("T", &[])]), &generic(&[("T", NUM)])),
        ["p.B"]
    );
}

#[test]
fn a_changed_bound_is_reported() {
    let other: &[&str] = &["java.lang.CharSequence"];
    assert_eq!(
        rows(&generic(&[("T", NUM)]), &generic(&[("T", other)])),
        ["p.B"]
    );
}

#[test]
fn removing_every_type_parameter_is_reported() {
    assert_eq!(rows(&generic(&[("T", &[])]), &generic(&[])), ["p.B"]);
}

#[test]
fn swapped_bounds_are_reported() {
    let other: &[&str] = &["java.lang.CharSequence"];
    let old = generic(&[("A", NUM), ("B", other)]);
    let new = generic(&[("A", other), ("B", NUM)]);
    assert_eq!(rows(&old, &new), ["p.B"]);
}
