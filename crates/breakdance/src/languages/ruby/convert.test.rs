//! Unit tests for `convert`, kept beside the code they check.

use super::*;

/// Each YARD visibility word names its model visibility.
#[test]
fn a_visibility_word_names_its_visibility() {
    assert_eq!(Conversion::visibility(Some("public")), Visibility::Public);
    assert_eq!(
        Conversion::visibility(Some("protected")),
        Visibility::Protected
    );
    assert_eq!(Conversion::visibility(Some("private")), Visibility::Private);
}

/// An unknown word, or none, is an unknown visibility.
#[test]
fn an_unknown_visibility_word_is_unknown() {
    assert_eq!(
        Conversion::visibility(Some("module_function")),
        Visibility::Unknown
    );
    assert_eq!(Conversion::visibility(None), Visibility::Unknown);
}

/// Grouping keeps each key's items in the order they came.
#[test]
fn groups_keep_their_items_in_order() {
    let items = [("b", 1), ("a", 2), ("b", 3)].map(|(k, v)| (k.to_string(), v));
    assert_eq!(
        Conversion::grouped(items.into_iter()),
        [("a".to_string(), vec![2]), ("b".to_string(), vec![1, 3])]
    );
}

/// A supertype is added once per relation and target.
#[test]
fn a_supertype_is_added_once() {
    let ty = TypeRef::text("::Base");
    let list = Conversion::with_supertype(vec![], "extends", ty.clone());
    let list = Conversion::with_supertype(list, "extends", TypeRef::text("Base"));
    let list = Conversion::with_supertype(list, "includes", ty);
    let relations: Vec<&str> = list.iter().map(|s| s.relation.as_str()).collect();
    assert_eq!(relations, ["extends", "includes"]);
}

/// Spec, test and vendor code is not kept.
#[test]
fn spec_and_vendor_code_is_not_kept() {
    let page = |file: &str| {
        let html = format!(
            "<html><body><div id=\"content\"><h1>Class: Z</h1><dl><dt>Defined in:</dt>\
             <dd>{file}</dd></dl></div></body></html>"
        );
        super::super::parsers::yard::page::YardPage::read(&html)
            .namespace
            .expect("a class page")
    };
    assert!(Conversion::kept(&page("lib/z.rb")));
    assert!(!Conversion::kept(&page("spec/z_spec.rb")));
    assert!(!Conversion::kept(&page("./gems/vendor/z.rb")));
}

/// A symbol without a location takes its nearest located ancestor's file with no line, derived
/// when that file is.
#[test]
fn a_symbol_without_a_location_takes_its_ancestors_file() {
    let located = |id: &str, parent: Option<&str>, line, derived| {
        let symbol = Symbol {
            parent: parent.map(String::from),
            location: Some(Location {
                linked: false,
                file: format!("lib/{id}.rb"),
                line: Some(line),
            }),
            ..Symbol::new(id, Kind::Class, id)
        };
        Ext::new().flag("location.derived", derived).apply(symbol)
    };
    let bare = |id: &str, parent: &str| Symbol {
        parent: Some(parent.to_string()),
        ..Symbol::new(id, Kind::Constant, id)
    };
    let symbols = [
        located("a", None, 1, false),
        located("d", None, 1, true),
        located("a#m", Some("a"), 7, false),
        bare("a::C", "a"),
        bare("a#m2", "a#m"),
        bare("d::C", "d"),
        bare("x::C", "x"),
    ];
    let out = Conversion::located(symbols.into_iter().map(|s| (s.id.clone(), s)).collect());
    let at = |id: &str| {
        let s = &out[id];
        let derived = s.ext.get("location.derived") == Some(&Value::Bool(true));
        s.location.clone().map(|l| (l.file, l.line, derived))
    };
    assert_eq!(at("a#m"), Some(("lib/a#m.rb".into(), Some(7), false)));
    assert_eq!(at("a::C"), Some(("lib/a.rb".into(), None, false)));
    assert_eq!(at("a#m2"), Some(("lib/a#m.rb".into(), None, false)));
    assert_eq!(at("d::C"), Some(("lib/d.rb".into(), None, true)));
    assert_eq!(at("x::C"), None);
}
