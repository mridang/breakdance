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

/// A symbol without a location takes its nearest located ancestor's file, with no line, derived when
/// that file is.
#[test]
fn a_symbol_without_a_location_takes_its_ancestors_file() {
    let located = |id: &str, parent: Option<&str>, line, derived| {
        let symbol = Symbol {
            parent: parent.map(String::from),
            location: Some(Location {
                linked: false,
                file: format!("lib/{id}.dart"),
                line,
            }),
            ..Symbol::new(id, Kind::Class, id)
        };
        Ext::new().flag("location.derived", derived).apply(symbol)
    };
    let bare = |id: &str, parent: &str| Symbol {
        parent: Some(parent.to_string()),
        ..Symbol::new(id, Kind::Field, id)
    };
    let symbols = vec![
        located("a", None, Some(4), false),
        located("d", None, None, true),
        located("a.m", Some("a"), Some(7), false),
        bare("a.f", "a"),
        bare("a.m.p", "a.m"),
        bare("d.f", "d"),
        bare("x.f", "x"),
        Symbol::new("pkg", Kind::Package, "pkg"),
        Symbol {
            location: Some(Location {
                linked: true,
                file: "lib/pkg.dart".into(),
                line: None,
            }),
            ..Symbol::new("package:pkg/pkg.dart", Kind::Package, "pkg")
        },
        Symbol {
            parent: Some("package:pkg/pkg.dart".into()),
            ..Symbol::new("package:pkg/pkg.dart#top", Kind::Function, "top")
        },
    ];
    let out = Conversion::located(symbols);
    let at = |id: &str| {
        let s = out.iter().find(|s| s.id == id)?;
        let derived = s.ext.get("location.derived") == Some(&Value::Bool(true));
        s.location.clone().map(|l| (l.file, l.line, derived))
    };
    assert_eq!(at("a.m"), Some(("lib/a.m.dart".into(), Some(7), false)));
    assert_eq!(at("a.f"), Some(("lib/a.dart".into(), None, false)));
    assert_eq!(at("a.m.p"), Some(("lib/a.m.dart".into(), None, false)));
    assert_eq!(at("d.f"), Some(("lib/d.dart".into(), None, true)));
    assert_eq!(at("x.f"), None);
    assert_eq!(at("package:pkg/pkg.dart#top"), None);
}

#[test]
fn use_result_and_internal_come_from_their_annotations() {
    let described = |annotations: &[&str]| {
        let symbol = Symbol::new("pkg.C.m", Kind::Method, "m");
        let annotations = annotations.iter().map(|a| a.to_string()).collect();
        Conversion::described(symbol, annotations, None, false)
    };
    let plain = described(&["override"]);
    assert!(!plain.ext.contains_key("use_result"));
    assert!(!plain.internal);
    let result = described(&["useResult"]);
    assert_eq!(result.ext["use_result"], json!(true));
    assert!(described(&["visibleForTesting"]).internal);
}
