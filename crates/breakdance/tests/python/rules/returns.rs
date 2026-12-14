//! RETURN_TYPE_CHANGED: a return annotation disappears.

use super::testing::{function, package, run};
use breakdance::languages::python::parser::adapt_html;
use breakdance::languages::python::rules::return_type_changed::*;
use breakdance::model::Kind;

#[test]
fn a_removed_return_annotation_is_one_finding() {
    let old = package(vec![function(
        "pkg.f",
        Kind::Function,
        "pkg",
        vec![],
        Some("int"),
    )]);
    let new = package(vec![function("pkg.f", Kind::Function, "pkg", vec![], None)]);
    let findings = run(&ReturnTypeChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The function f no longer returns int. Code that uses the result fails."
    );
}

#[test]
fn a_changed_return_annotation_is_one_finding() {
    let old = package(vec![function(
        "pkg.f",
        Kind::Function,
        "pkg",
        vec![],
        Some("int"),
    )]);
    let new = package(vec![function(
        "pkg.f",
        Kind::Function,
        "pkg",
        vec![],
        Some("str"),
    )]);
    let findings = run(&ReturnTypeChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The function f now returns str, not int. Code that expects int fails."
    );
}

#[test]
fn a_return_annotation_widened_to_none_is_one_finding() {
    let old = package(vec![function(
        "pkg.f",
        Kind::Function,
        "pkg",
        vec![],
        Some("int"),
    )]);
    let new = package(vec![function(
        "pkg.f",
        Kind::Function,
        "pkg",
        vec![],
        Some("int | None"),
    )]);
    let findings = run(&ReturnTypeChanged, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The function f now returns int | None, not int. Code that expects int fails."
    );
}

#[test]
fn a_return_annotation_narrowed_from_none_gives_no_finding() {
    let old = package(vec![function(
        "pkg.f",
        Kind::Function,
        "pkg",
        vec![],
        Some("int | None"),
    )]);
    let new = package(vec![function(
        "pkg.f",
        Kind::Function,
        "pkg",
        vec![],
        Some("int"),
    )]);
    assert!(run(&ReturnTypeChanged, &old, &new).is_empty());
}

/// One mkdocstrings module page `pkg` with the function `a()` whose heading shows no return
/// annotation, as the benchmark renders it with `show_source` off.
fn no_annotation_page() -> String {
    r#"<html><body>
<div class="doc doc-object doc-module">
<a id="pkg"></a>
<h1 id="pkg_1">pkg</h1>
<div class="doc doc-contents first"><div class="doc doc-children">
<div class="doc doc-object doc-function">
<h2 id="pkg.a" class="doc doc-heading"><code
class="highlight language-python">a()</code></h2>
<div class="doc doc-contents "></div></div>
</div></div></div>
</body></html>"#
        .to_string()
}

/// Benchmark case diff-33: `def a() -> int` becomes `def a() -> str`, which breaks a caller that
/// assigns the result to an `int`. With `show_source` off the page shows `a()` on both sides, so
/// the return annotation is not on the page.
#[test]
#[ignore = "IMPOSSIBLE_HTML with show_source off: the return annotation is not on the page"]
fn a_return_annotation_changed_from_int_to_str_is_breaking() {
    let page = no_annotation_page();
    let old = adapt_html(&[&page]).unwrap();
    let new = adapt_html(&[&page]).unwrap();
    assert!(!run(&ReturnTypeChanged, &old, &new).is_empty());
}

#[test]
fn a_return_change_carries_the_old_and_new_text_and_none_for_a_removed_one() {
    use breakdance::ir::taxonomy::Code;
    let old = package(vec![function(
        "pkg.f",
        Kind::Function,
        "pkg",
        vec![],
        Some("int"),
    )]);
    let removed = package(vec![function("pkg.f", Kind::Function, "pkg", vec![], None)]);
    let findings = run(&ReturnTypeChanged, &old, &removed);
    assert_eq!(findings[0].facts.code, Code::ReturnTypeChanged);
    assert_eq!(findings[0].facts.before.as_deref(), Some("int"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("(none)"));

    let changed = package(vec![function(
        "pkg.f",
        Kind::Function,
        "pkg",
        vec![],
        Some("str"),
    )]);
    let findings = run(&ReturnTypeChanged, &old, &changed);
    assert_eq!(findings[0].facts.before.as_deref(), Some("int"));
    assert_eq!(findings[0].facts.after.as_deref(), Some("str"));
}
