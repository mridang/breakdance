//! The PARAMETER_DECLARATION_REMOVED, PARAMETER_ORDER_CHANGED and PARAMETER_KIND_CHANGED rules over function pairs.

use super::parameter_fixtures::{f, two_positional};
use super::testing::{package, param, run};
use breakdance::languages::python::parser::adapt_html;
use breakdance::languages::python::rules::{
    parameter_declaration_removed::*, parameter_kind_changed::*, parameter_order_changed::*,
    parameter_required_added::*, parameter_required_changed::*,
};
use breakdance::model::ParamKind as Model;

#[test]
fn removing_a_parameter_is_one_finding_named_by_it() {
    let old = package(vec![two_positional()]);
    let new = package(vec![f(vec![param("a", Model::Positional, false, None)])]);
    let findings = run(&ParameterDeclarationRemoved, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The parameter b of the function f was removed. Calls that pass it fail."
    );
}

#[test]
fn a_removed_keyword_only_parameter_swallowed_by_kwargs_gives_no_finding() {
    let old = package(vec![f(vec![param("k", Model::KeywordOnly, false, None)])]);
    let new = package(vec![f(vec![param(
        "kw",
        Model::KeywordVariadic,
        false,
        None,
    )])]);
    assert!(run(&ParameterDeclarationRemoved, &old, &new).is_empty());
}

#[test]
fn swapping_positional_parameters_moves_both() {
    let old = package(vec![two_positional()]);
    let new = package(vec![f(vec![
        param("b", Model::Positional, false, None),
        param("a", Model::Positional, false, None),
    ])]);
    let findings = run(&ParameterOrderChanged, &old, &new);
    assert_eq!(findings.len(), 2);
    assert_eq!(
        findings[0].message,
        "The parameter a of the function f moved from position 0 to 1. Positional calls fail."
    );
}

#[test]
fn a_positional_parameter_that_keeps_its_index_is_not_moved() {
    let old = package(vec![two_positional()]);
    assert!(run(&ParameterOrderChanged, &old, &old).is_empty());
}

#[test]
fn a_positional_only_parameter_made_keyword_only_changes_kind() {
    let old = package(vec![f(vec![param(
        "a",
        Model::PositionalOnly,
        false,
        None,
    )])]);
    let new = package(vec![f(vec![param("a", Model::KeywordOnly, false, None)])]);
    let findings = run(&ParameterKindChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The parameter a of the function f is now passed as keyword_only, not positional_only. Calls written for the old form can fail."
    );
}

#[test]
fn unchanged_variadic_parameters_do_not_change_kind() {
    let params = || {
        vec![
            param("args", Model::Variadic, false, None),
            param("kwargs", Model::KeywordVariadic, false, None),
        ]
    };
    let old = package(vec![f(params())]);
    assert!(run(&ParameterKindChanged, &old, &old).is_empty());
}

#[test]
fn an_optional_parameter_that_becomes_required_is_one_finding() {
    let old = package(vec![f(vec![param(
        "a",
        Model::Positional,
        true,
        Some("1"),
    )])]);
    let new = package(vec![f(vec![param("a", Model::Positional, false, None)])]);
    let findings = run(&ParameterRequiredChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The parameter a of the function f is now required. Calls without it fail."
    );
}

#[test]
fn a_required_parameter_that_stays_required_gives_no_finding() {
    let old = package(vec![f(vec![param("a", Model::Positional, false, None)])]);
    assert!(run(&ParameterRequiredChanged, &old, &old).is_empty());
}

/// One mkdocstrings module page `pkg` with the function `a` whose heading shows `signature`, as
/// the benchmark renders it with `show_source` off.
fn function_page(signature: &str) -> String {
    format!(
        r#"<html><body>
<div class="doc doc-object doc-module">
<a id="pkg"></a>
<h1 id="pkg_1">pkg</h1>
<div class="doc doc-contents first"><div class="doc doc-children">
<div class="doc doc-object doc-function">
<h2 id="pkg.a" class="doc doc-heading"><code
class="highlight language-python">{signature}</code></h2>
<div class="doc doc-contents "></div></div>
</div></div></div>
</body></html>"#
    )
}

/// Benchmark case diff-15: `def a(*, x)` becomes `def a(x, /)`, which is breaking for a caller that
/// passes `x` by name. The page shows `a(x)` on the new side, the page of the compatible pair
/// `def a(*, x)` to `def a(x)`, so the HTML cannot show the `/` marker.
#[test]
#[ignore = "IMPOSSIBLE_HTML with show_source off: the / marker is not on the page"]
fn a_keyword_only_parameter_made_positional_only_is_breaking() {
    let old = adapt_html(&[&function_page("a(*, x)")]).unwrap();
    let new = adapt_html(&[&function_page("a(x)")]).unwrap();
    assert!(!run(&ParameterKindChanged, &old, &new).is_empty());
}

/// Benchmark case diff-16: `def a(x)` becomes `def a(x, /)`, which breaks a caller that passes `x`
/// by name. The page renders `a(x)` on both sides, so the change is not on the page.
#[test]
#[ignore = "IMPOSSIBLE_HTML with show_source off: the / marker is not on the page"]
fn a_parameter_made_positional_only_is_breaking() {
    let old = adapt_html(&[&function_page("a(x)")]).unwrap();
    let new = adapt_html(&[&function_page("a(x)")]).unwrap();
    assert!(!run(&ParameterKindChanged, &old, &new).is_empty());
}

/// Benchmark case diff-19: `def a(x)` becomes `def a(*x)`, which breaks a caller that passes `x`
/// by name. The page of `def a(x, /)` to `def a(*x)` (compatible) reads the same, so no HTML run
/// can tell the two pairs apart without a false alarm on the compatible one.
#[test]
#[ignore = "IMPOSSIBLE_HTML with show_source off: the same pages as a compatible pair"]
fn a_positional_parameter_made_variadic_is_breaking() {
    let old = adapt_html(&[&function_page("a(x)")]).unwrap();
    let new = adapt_html(&[&function_page("a(*x)")]).unwrap();
    assert!(!run(&ParameterKindChanged, &old, &new).is_empty());
}

#[test]
fn each_parameter_rule_names_its_parameter_and_the_values_it_changed() {
    use breakdance::ir::taxonomy::Code;
    let old = package(vec![two_positional()]);
    let new = package(vec![f(vec![param("a", Model::Positional, false, None)])]);
    let removed = run(&ParameterDeclarationRemoved, &old, &new);
    assert_eq!(removed[0].facts.code, Code::ParameterRemoved);
    assert_eq!(removed[0].facts.parameter.as_deref(), Some("b"));

    let swapped = package(vec![f(vec![
        param("b", Model::Positional, false, None),
        param("a", Model::Positional, false, None),
    ])]);
    let moved = run(&ParameterOrderChanged, &old, &swapped);
    assert_eq!(moved[0].facts.code, Code::ParameterMoved);
    assert_eq!(moved[0].facts.parameter.as_deref(), Some("a"));
    assert_eq!(moved[0].facts.before.as_deref(), Some("0"));
    assert_eq!(moved[0].facts.after.as_deref(), Some("1"));

    let keyword = package(vec![f(vec![param("a", Model::KeywordOnly, false, None)])]);
    let kind = run(
        &ParameterKindChanged,
        &package(vec![f(vec![param("a", Model::Positional, false, None)])]),
        &keyword,
    );
    assert_eq!(kind[0].facts.code, Code::ParameterPassingChanged);
    assert_eq!(kind[0].facts.before.as_deref(), Some("positional"));
    assert_eq!(kind[0].facts.after.as_deref(), Some("keyword_only"));

    let optional = package(vec![f(vec![param("a", Model::Positional, true, None)])]);
    let required = package(vec![f(vec![param("a", Model::Positional, false, None)])]);
    let made = run(&ParameterRequiredChanged, &optional, &required);
    assert_eq!(made[0].facts.code, Code::ParameterMadeRequired);
    assert_eq!(made[0].facts.parameter.as_deref(), Some("a"));

    let added = run(
        &ParameterRequiredAdded,
        &package(vec![f(vec![param("a", Model::Positional, false, None)])]),
        &package(vec![f(vec![
            param("a", Model::Positional, false, None),
            param("b", Model::Positional, false, None),
        ])]),
    );
    assert_eq!(added[0].facts.code, Code::ParameterAdded);
    assert_eq!(added[0].facts.parameter.as_deref(), Some("b"));
}

#[test]
fn renaming_a_positional_only_parameter_gives_no_removed_and_no_added_parameter() {
    let at = |name: &str| {
        package(vec![f(vec![param(
            name,
            Model::PositionalOnly,
            false,
            None,
        )])])
    };
    assert!(run(&ParameterDeclarationRemoved, &at("a"), &at("value")).is_empty());
    assert!(run(&ParameterRequiredAdded, &at("a"), &at("value")).is_empty());
}

#[test]
fn renaming_a_positional_or_keyword_parameter_is_a_removed_and_an_added_parameter() {
    let at = |name: &str| package(vec![f(vec![param(name, Model::Positional, false, None)])]);
    assert_eq!(
        run(&ParameterDeclarationRemoved, &at("a"), &at("value")).len(),
        1
    );
    assert_eq!(
        run(&ParameterRequiredAdded, &at("a"), &at("value")).len(),
        1
    );
}

#[test]
fn renaming_a_keyword_only_parameter_is_a_removed_and_an_added_parameter() {
    let at = |name: &str| package(vec![f(vec![param(name, Model::KeywordOnly, false, None)])]);
    assert_eq!(
        run(&ParameterDeclarationRemoved, &at("size"), &at("length")).len(),
        1
    );
    assert_eq!(
        run(&ParameterRequiredAdded, &at("size"), &at("length")).len(),
        1
    );
}

#[test]
fn dropping_a_positional_only_parameter_is_still_a_removed_parameter() {
    let old = package(vec![f(vec![
        param("a", Model::PositionalOnly, false, None),
        param("b", Model::PositionalOnly, false, None),
    ])]);
    let new = package(vec![f(vec![param(
        "a",
        Model::PositionalOnly,
        false,
        None,
    )])]);
    assert_eq!(run(&ParameterDeclarationRemoved, &old, &new).len(), 1);
}
