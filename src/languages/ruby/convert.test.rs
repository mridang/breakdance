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
        super::super::page::YardPage::read(&html)
            .namespace
            .expect("a class page")
    };
    assert!(Conversion::kept(&page("lib/z.rb")));
    assert!(!Conversion::kept(&page("spec/z_spec.rb")));
    assert!(!Conversion::kept(&page("./gems/vendor/z.rb")));
}
