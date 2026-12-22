//! Module pages pdoc 15 writes, read as HTML through the same entry point as mkdocstrings pages.

use crate::common::*;
use breakdance::languages::python::parser::adapt_html;
use breakdance::model::*;

const PDOC_PAGE: &str = include_str!("../../fixtures/python/samples/pdoc/richpkg.html");

const PDOC_REDIRECT: &str = r#"<!doctype html><html><head><meta http-equiv="refresh" content="0; url=./richpkg.html"/></head></html>"#;

#[test]
fn pdoc_pages_give_every_module_member_with_its_dotted_path() {
    let s = adapt_html(&[PDOC_PAGE]).unwrap();
    assert_eq!(s.package, "richpkg");
    assert_eq!(s.source.tool, "pdoc (html)");
    for id in [
        "richpkg.LIMIT",
        "richpkg.helper",
        "richpkg.Base",
        "richpkg.Base.make",
        "richpkg.Base.size",
        "richpkg.Point.x",
    ] {
        get(&s, id);
    }
}

#[test]
fn pdoc_classmethod_reads_as_a_method_with_its_constructor_receiver() {
    let s = adapt_html(&[PDOC_PAGE]).unwrap();
    assert_eq!(get(&s, "richpkg.Base.make").kind, Kind::Method);
    assert_eq!(get(&s, "richpkg.Point.__init__").kind, Kind::Constructor);
}

#[test]
fn pdoc_redirect_page_beside_the_module_page_is_skipped() {
    let s = adapt_html(&[PDOC_REDIRECT, PDOC_PAGE]).unwrap();
    assert_eq!(s.package, "richpkg");
}

#[test]
fn pdoc_input_without_a_module_page_is_an_error() {
    let e = adapt_html(&[r#"<meta name="generator" content="pdoc 15.0.4"/>"#]).unwrap_err();
    assert!(e.to_string().contains("no pdoc module pages"), "{e}");
}

/// pdoc 15.0.4's pages for two versions of a package that holds compatible changes (a parameter
/// widened to `Any` or to a superclass, a return narrowed to a subclass, a base replaced by a
/// subclass, an annotation added to an attribute, a key added to a `total=False` typed dictionary)
/// next to the breaking ones.
const NB_OLD: &str = include_str!("../../fixtures/python/samples/pdoc/nb/old.html");
const NB_NEW: &str = include_str!("../../fixtures/python/samples/pdoc/nb/new.html");

/// The rule and symbol of each finding a change from one version of the `spk` package to the other
/// reports, sorted.
fn findings(old: &str, new: &str) -> Vec<(String, String)> {
    let old = adapt_html(&[old]).unwrap();
    let new = adapt_html(&[new]).unwrap();
    let mut found = crate::rules::testing::run_all(&old, &new);
    found.sort();
    found
}

#[test]
fn pdoc_pages_report_each_breaking_change_of_the_package_and_nothing_that_is_compatible() {
    let mut expected: Vec<(String, String)> = [
        ("OBJECT_DECLARATION_REMOVED", "spk.Holder.Inner.gone"),
        ("TYPE_SUPERTYPE_REMOVED", "spk.BadBase"),
        ("PARAMETER_TYPE_CHANGED", "spk.bad_param"),
        ("RETURN_TYPE_CHANGED", "spk.bad_parent"),
        ("RETURN_TYPE_CHANGED", "spk.bad_return"),
        ("INTERFACE_MEMBER_ADDED", "spk.Abc.two"),
        ("INTERFACE_MEMBER_ADDED", "spk.BadTyped.two"),
        ("ATTRIBUTE_TYPE_CHANGED", "spk.Holder.bad_attr"),
    ]
    .into_iter()
    .map(|(rule, symbol)| (rule.to_string(), symbol.to_string()))
    .collect();
    expected.sort();
    assert_eq!(findings(NB_OLD, NB_NEW), expected);
}

#[test]
fn a_class_nested_in_a_class_is_a_member_of_it() {
    let s = adapt_html(&[NB_NEW]).unwrap();
    let inner = get(&s, "spk.Holder.Inner");
    assert_eq!(inner.parent.as_deref(), Some("spk.Holder"));
    assert_eq!(
        get(&s, "spk.Holder.Inner.go").parent.as_deref(),
        Some("spk.Holder.Inner")
    );
    assert!(s.symbols.iter().all(|symbol| symbol.id != "spk.Inner"));
}

#[test]
fn a_property_pdoc_shows_without_decorators_is_abstract_when_its_source_says_so() {
    let s = adapt_html(&[NB_NEW]).unwrap();
    assert!(
        get(&s, "spk.Abc.two")
            .modifiers
            .iter()
            .any(|m| m == "abstract")
    );
}

#[test]
fn a_typed_dictionary_declared_with_total_false_is_marked_not_total() {
    let s = adapt_html(&[NB_NEW]).unwrap();
    assert_eq!(
        get(&s, "spk.Typed").ext.get("typeddict.not_total"),
        Some(&serde_json::Value::Bool(true))
    );
    assert!(
        !get(&s, "spk.BadTyped")
            .ext
            .contains_key("typeddict.not_total")
    );
}
