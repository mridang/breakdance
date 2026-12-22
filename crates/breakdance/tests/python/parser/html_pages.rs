//! Module pages read as HTML: the members, their dotted paths and the pages that are skipped.

use crate::common::*;
use breakdance::languages::python::parser::adapt_html;
use breakdance::model::*;

#[test]
fn html_pages_give_every_module_member_with_its_dotted_path() {
    let s = adapt_html(&[HTML_PAGE]).unwrap();
    assert_eq!(s.package, "pkg");
    assert_eq!(s.source.tool, "mkdocstrings-python (html)");
    for id in [
        "pkg.LIMIT",
        "pkg.pos",
        "pkg.spread",
        "pkg.Base",
        "pkg.Base.method",
        "pkg.Base.build",
        "pkg.Base.size",
        "pkg.sub",
        "pkg.sub.f",
    ] {
        get(&s, id);
    }
    assert_eq!(get(&s, "pkg.LIMIT").kind, Kind::Constant);
    assert_eq!(get(&s, "pkg.LIMIT").ty.as_ref().unwrap().text, "int");
    assert_eq!(get(&s, "pkg.LIMIT").value.as_deref(), Some("5"));
}

#[test]
fn html_symbols_list_what_the_page_cannot_give() {
    let s = adapt_html(&[HTML_PAGE]).unwrap();
    assert!(!s.symbols.is_empty());
    for sym in &s.symbols {
        let missing = sym.ext["htmlMissing"].as_array().unwrap();
        assert!(missing.iter().any(|m| m == "decorators"), "{}", sym.id);
        assert!(missing.iter().any(|m| m == "exports"), "{}", sym.id);
    }
}

#[test]
fn html_docstring_is_rendered_text_without_tables_or_titles() {
    let s = adapt_html(&[HTML_PAGE]).unwrap();
    assert_eq!(get(&s, "pkg.Base.method").docs.as_deref(), Some("Do it."));
    assert_eq!(get(&s, "pkg").docs.as_deref(), Some("Module doc."));
}

#[test]
fn html_submodule_page_nests_under_its_package_and_pages_without_modules_are_skipped() {
    let sub_only = r##"<div class="doc doc-object doc-module"><a id="pkg.sub"></a><h1>pkg.sub</h1>
<div class="doc doc-contents"><div class="doc doc-children">
<div class="doc doc-object doc-function"><h2 id="pkg.sub.f"
class="doc doc-heading"><code>f()</code></h2></div>
</div></div></div>"##;
    let s = adapt_html(&[sub_only, "<html><body><h1>404</h1></body></html>"]).unwrap();
    assert_eq!(s.package, "pkg");
    assert_eq!(get(&s, "pkg.sub.f").kind, Kind::Function);
    assert_eq!(get(&s, "pkg").kind, Kind::Package);
}

#[test]
fn html_input_without_a_module_page_is_an_error() {
    let e = adapt_html(&["<html><body><h1>404</h1></body></html>"]).unwrap_err();
    assert!(
        e.to_string()
            .contains("no mkdocstrings-python module pages"),
        "{e}"
    );
    assert!(adapt_html(&[]).is_err());
}

/// mkdocstrings-python's pages for the same two versions of the package.
const NB_OLD: &str = include_str!("../../fixtures/python/samples/html/nb/old.html");
const NB_NEW: &str = include_str!("../../fixtures/python/samples/html/nb/new.html");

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
fn html_pages_report_each_breaking_change_of_the_package_and_nothing_that_is_compatible() {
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

/// The pages of a package that defines `moved_fn` and `MovedClass`, and of its next version, where
/// they are defined in a submodule and the package imports them.
const MOVED_OLD: &str = include_str!("../../fixtures/python/samples/html/reexport/old.html");
const MOVED_NEW: &str = include_str!("../../fixtures/python/samples/html/reexport/new.html");

#[test]
fn a_function_and_a_class_moved_to_a_submodule_and_re_exported_are_not_reported() {
    let old = adapt_html(&[MOVED_OLD]).unwrap();
    let new = adapt_html(&[MOVED_NEW]).unwrap();
    assert!(crate::rules::testing::run_all(&old, &new).is_empty());
}

#[test]
fn a_re_exported_function_keeps_its_signature_and_is_marked() {
    let new = adapt_html(&[MOVED_NEW]).unwrap();
    let moved = get(&new, "spk.moved_fn");
    assert_eq!(moved.signature.as_ref().unwrap().params.len(), 1);
    assert_eq!(
        moved.ext.get("reexport"),
        Some(&serde_json::Value::Bool(true))
    );
    assert!(!get(&new, "spk.impl.moved_fn").ext.contains_key("reexport"));
}

#[test]
fn a_function_dropped_from_a_package_that_re_exported_it_is_still_reported() {
    let old = adapt_html(&[MOVED_NEW]).unwrap();
    let new = crate::rules::testing::without(&old, "spk.moved_fn");
    assert_eq!(
        crate::rules::testing::run_all(&old, &new),
        [(
            "OBJECT_DECLARATION_REMOVED".to_string(),
            "spk.moved_fn".to_string()
        )]
    );
}

/// The pages of a package that re-exports a class, an enum and a typed dictionary of its
/// submodule, and of the submodule, in two versions.
const REEXPORT_OLD: [&str; 2] = [
    include_str!("../../fixtures/python/samples/html/reexport-members/old-package.html"),
    include_str!("../../fixtures/python/samples/html/reexport-members/old-classes.html"),
];
const REEXPORT_NEW: [&str; 2] = [
    include_str!("../../fixtures/python/samples/html/reexport-members/new-package.html"),
    include_str!("../../fixtures/python/samples/html/reexport-members/new-classes.html"),
];

#[test]
fn a_changed_member_of_a_re_exported_class_is_reported_once_by_its_defining_module() {
    let old = adapt_html(&REEXPORT_OLD).unwrap();
    let new = adapt_html(&REEXPORT_NEW).unwrap();
    let mut found = crate::rules::testing::run_all(&old, &new);
    found.sort();
    let owner = "erroneous.spike.classes";
    let mut expected = vec![
        ("ATTRIBUTE_TYPE_CHANGED", "Point.type_field"),
        ("OBJECT_DECLARATION_REMOVED", "Color.BLUE"),
        ("OBJECT_DECLARATION_REMOVED", "Holder.m_removed"),
        ("PARAMETER_REQUIRED_ADDED", "Holder.m_param"),
    ]
    .into_iter()
    .map(|(rule, name)| (rule.to_string(), format!("{owner}.{name}")))
    .collect::<Vec<_>>();
    expected.sort();
    assert_eq!(found, expected);
}

#[test]
fn a_class_dropped_from_the_package_that_re_exported_it_is_still_reported() {
    let old = adapt_html(&REEXPORT_OLD).unwrap();
    let new = crate::rules::testing::without(&old, "erroneous.spike.Holder");
    assert_eq!(
        crate::rules::testing::run_all(&old, &new),
        [(
            "OBJECT_DECLARATION_REMOVED".to_string(),
            "erroneous.spike.Holder".to_string()
        )]
    );
}
