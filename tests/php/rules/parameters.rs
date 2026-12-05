//! Parameter lists: a removed trailing parameter is not breaking, a removed leading one is.

use super::*;

#[test]
fn a_removed_trailing_parameter_is_not_breaking() {
    let old = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![
            param("one", ParamKind::Positional, Some("int")),
            param("options", ParamKind::Positional, Some("array")),
        ],
        None,
    )];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("one", ParamKind::Positional, Some("int"))],
        None,
    )];
    assert!(run("PARAMETER_DECLARATION_REMOVED", old, new).is_empty());
}

#[test]
fn a_removed_leading_parameter_shifts_the_rest_and_is_breaking() {
    let old = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![
            param("one", ParamKind::Positional, None),
            param("two", ParamKind::Positional, None),
        ],
        None,
    )];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("two", ParamKind::Positional, None)],
        None,
    )];
    let found = messages("PARAMETER_DECLARATION_REMOVED", old, new);
    assert_eq!(
        found,
        vec![(
            "A::m".to_string(),
            "parameter of A::m removed: one".to_string()
        )]
    );
}

#[test]
fn a_parameter_widened_to_a_union_with_the_old_type_is_not_a_change() {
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
        vec![param("x", ParamKind::Positional, Some("int|string"))],
        None,
    )];
    assert!(run("PARAMETER_TYPE_CHANGED", old, new).is_empty());
}

#[test]
fn a_parameter_narrowed_to_a_union_without_the_old_type_is_a_change() {
    let old = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("x", ParamKind::Positional, Some("int|string"))],
        None,
    )];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("x", ParamKind::Positional, Some("int"))],
        None,
    )];
    assert!(!run("PARAMETER_TYPE_CHANGED", old, new).is_empty());
}

#[test]
fn a_constructor_widened_on_a_concrete_class_is_not_breaking() {
    let old = vec![callable(
        "A",
        "__construct",
        Vis::Public,
        vec![param("x", ParamKind::Positional, Some("int"))],
        None,
    )];
    let new = vec![callable(
        "A",
        "__construct",
        Vis::Public,
        vec![param("x", ParamKind::Positional, Some("int|string"))],
        None,
    )];
    assert!(run("PARAMETER_TYPE_CHANGED", old, new).is_empty());
}

#[test]
fn an_interface_method_widened_is_breaking_for_its_implementers() {
    let old = vec![
        sym("I", Kind::Interface, Vis::Public),
        callable(
            "I",
            "m",
            Vis::Public,
            vec![param("x", ParamKind::Positional, Some("int"))],
            None,
        ),
    ];
    let new = vec![
        sym("I", Kind::Interface, Vis::Public),
        callable(
            "I",
            "m",
            Vis::Public,
            vec![param("x", ParamKind::Positional, Some("int|string"))],
            None,
        ),
    ];
    let found = messages("PARAMETER_TYPE_CHANGED", old, new);
    assert_eq!(
        found,
        vec![(
            "I::m".to_string(),
            "parameter of I::m changed type: x: int -> int|string".to_string()
        )]
    );
}

/// A parameter with a default value, so a caller may leave it out.
fn defaulted(name: &str) -> ModelParam {
    ModelParam {
        optional: true,
        default: Some("2".into()),
        ..param(name, ParamKind::Positional, None)
    }
}

#[test]
fn a_default_that_a_required_parameter_follows_is_not_breaking() {
    let old = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![defaulted("a"), param("b", ParamKind::Positional, None)],
        None,
    )];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![param("a", ParamKind::Positional, None), defaulted("b")],
        None,
    )];
    assert!(run("PARAMETER_REQUIRED_CHANGED", old, new).is_empty());
}

/// An optional parameter with the given default value.
fn valued(name: &str, value: &str) -> ModelParam {
    ModelParam {
        default: Some(value.into()),
        ..defaulted(name)
    }
}

#[test]
fn a_changed_default_of_an_optional_parameter_is_breaking() {
    let old = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![valued("a", "1")],
        None,
    )];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![valued("a", "2")],
        None,
    )];
    assert_eq!(
        messages("PARAMETER_DEFAULT_CHANGED", old, new),
        vec![(
            "A::m".to_string(),
            "default value of A::m changed: a: 1 -> 2".to_string()
        )]
    );
}

#[test]
fn a_changed_default_that_a_required_parameter_follows_is_not_breaking() {
    let old = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![valued("a", "1"), param("b", ParamKind::Positional, None)],
        None,
    )];
    let new = vec![callable(
        "A",
        "m",
        Vis::Public,
        vec![valued("a", "2"), param("b", ParamKind::Positional, None)],
        None,
    )];
    assert!(run("PARAMETER_DEFAULT_CHANGED", old, new).is_empty());
}
