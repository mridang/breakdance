//! Unit tests for `convert`, kept beside the code they check.

use super::*;

#[test]
fn comment_markers_are_stripped() {
    assert_eq!(
        Conversion::uncommented("/// one\n/// two"),
        Some("one\ntwo".into())
    );
}

#[test]
fn an_empty_docstring_is_none() {
    assert_eq!(Conversion::uncommented("///"), None);
}

#[test]
fn parameter_kinds_have_their_names() {
    let param = |kind, optional| Param {
        name: "p".into(),
        kind,
        ty: None,
        optional,
        default: None,
    };
    let names = [
        param(ParamKind::KeywordOnly, false),
        param(ParamKind::KeywordOnly, true),
        param(ParamKind::Positional, false),
        param(ParamKind::Positional, true),
    ];
    assert_eq!(
        names.iter().map(Conversion::param_kind).collect::<Vec<_>>(),
        [
            "requiredNamed",
            "optionalNamed",
            "requiredPositional",
            "optionalPositional"
        ]
    );
}

#[test]
fn an_annotation_is_bare_without_its_prefix_and_arguments() {
    assert_eq!(Conversion::bare("meta.Deprecated('x')"), "Deprecated");
}

#[test]
fn a_deprecated_annotation_gives_its_message() {
    let annotations = vec!["Deprecated(message: r'use new')".to_string()];
    let deprecation = Conversion::deprecation(&annotations, false);
    assert_eq!(
        deprecation.and_then(|d| d.message).as_deref(),
        Some("use new")
    );
}

#[test]
fn a_deprecated_badge_alone_has_no_message() {
    let deprecation = Conversion::deprecation(&[], true);
    assert!(deprecation.is_some_and(|d| d.message.is_none()));
    assert!(Conversion::deprecation(&[], false).is_none());
}

#[test]
fn modifiers_keep_the_words_whose_condition_holds() {
    assert_eq!(
        Conversion::modifiers(&[(true, "abstract"), (false, "final"), (true, "base")]),
        ["abstract", "base"]
    );
}
