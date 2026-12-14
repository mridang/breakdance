//! Return and generic type rules: widened and narrowed results, record results and undecidable
//! types.

use super::*;

#[test]
fn widening_a_return_is_changed_return_type_and_narrowing_is_not() {
    let ret = |t: &str| snapshot(vec![class("C"), method("C", "n", &[], Some(t))]);
    let findings = run("RETURN_TYPE_CHANGED", &ret("int"), &ret("num"));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].facts.code, Code::ReturnTypeChanged);
    assert_eq!(findings[0].facts.kind, "method");
    assert_eq!(findings[0].facts.name, "n");
    assert_eq!(findings[0].facts.before.as_deref(), Some("int"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("num"));
    assert!(run("RETURN_TYPE_CHANGED", &ret("num"), &ret("int")).is_empty());
    assert_eq!(
        run("RETURN_TYPE_CHANGED", &ret("String"), &ret("String?")).len(),
        1
    );
    assert!(run("RETURN_TYPE_CHANGED", &ret("String?"), &ret("String")).is_empty());
}

#[test]
fn a_record_return_that_changes_shape_is_changed_return_type() {
    let ret = |t: &str| snapshot(vec![class("C"), method("C", "r", &[], Some(t))]);
    let findings = run(
        "RETURN_TYPE_CHANGED",
        &ret("(int a)"),
        &ret("(int a, int b)"),
    );
    assert_eq!(findings.len(), 1);
}

#[test]
fn widening_the_type_argument_of_a_future_return_is_changed_return_type() {
    let ret = |t: &str| snapshot(vec![class("C"), method("C", "n", &[], Some(t))]);
    assert_eq!(
        run(
            "RETURN_TYPE_CHANGED",
            &ret("Future<int>"),
            &ret("Future<Object>")
        )
        .len(),
        1
    );
    assert!(
        run(
            "RETURN_TYPE_CHANGED",
            &ret("Future<Object>"),
            &ret("Future<int>")
        )
        .is_empty()
    );
}

#[test]
fn a_type_the_snapshot_cannot_decide_is_not_reported() {
    let ret = |t: &str| snapshot(vec![class("C"), method("C", "n", &[], Some(t))]);
    assert!(run("RETURN_TYPE_CHANGED", &ret("T"), &ret("U")).is_empty());
}
