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

