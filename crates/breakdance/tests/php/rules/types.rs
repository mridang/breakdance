//! Parameter and return types: widening and narrowing are not breaking.

use super::*;

#[test]
fn a_parameter_gaining_null_is_a_widening_not_a_change() {
    let old = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("x", ParamKind::Positional, Some("int"))],
        None,
    )];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("x", ParamKind::Positional, Some("int|null"))],
        None,
    )];
    assert!(run("PARAMETER_TYPE_CHANGED", old, new).is_empty());
}

#[test]
fn a_parameter_widened_to_mixed_is_not_a_change() {
    let old = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("x", ParamKind::Positional, Some("int"))],
        None,
    )];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("x", ParamKind::Positional, Some("mixed"))],
        None,
    )];
    assert!(run("PARAMETER_TYPE_CHANGED", old, new).is_empty());
}

#[test]
fn a_return_type_losing_null_is_a_narrowing_not_a_change() {
    let old = vec![callable("A", "m", Vis::Public, vec![], Some("int|null"))];
    let new = vec![callable("A", "m", Vis::Public, vec![], Some("int"))];
    assert!(run("RETURN_TYPE_CHANGED", old, new).is_empty());
}

#[test]
fn dropping_a_return_type_is_breaking() {
    let old = vec![callable("A", "m", Vis::Public, vec![], Some("int"))];
    let new = vec![callable("A", "m", Vis::Public, vec![], None)];
    let found = messages("RETURN_TYPE_CHANGED", old, new);
    assert_eq!(
        found,
        vec![(
            "A::m".to_string(),
            "The method A::m no longer returns int. Code that uses the result fails.".to_string()
        )]
    );
}

#[test]
fn a_return_type_changed_only_in_case_is_not_a_change() {
    let old = vec![callable("A", "m", Vis::Public, vec![], Some("Thing"))];
    let new = vec![callable("A", "m", Vis::Public, vec![], Some("thing"))];
    assert!(run("RETURN_TYPE_CHANGED", old, new).is_empty());
}
