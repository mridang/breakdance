//! Kind and type rules: variables becoming constants, changed types and alias-to-defined changes.

use super::interfaces::package_page;
use super::*;
use crate::common::html_findings;

#[test]
fn a_variable_that_becomes_a_constant_is_flagged() {
    let old = make_snapshot(vec![make_variable("example.com/lib.V", "int")]);
    let mut konst = make_symbol("example.com/lib.V", Kind::Constant, Some("example.com/lib"));
    konst.ty = Some(ty("int"));
    let new = make_snapshot(vec![konst]);
    let findings = run("OBJECT_KIND_CHANGED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "V changed kind from variable to constant. Code that relies on the old kind fails."
    );
}

#[test]
fn a_variable_whose_type_changes_is_flagged() {
    let old = make_snapshot(vec![make_variable("example.com/lib.V", "int")]);
    let new = make_snapshot(vec![make_variable("example.com/lib.V", "string")]);
    let findings = run("MEMBER_TYPE_CHANGED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The type of the variable V changed from int to string. Code that expects int fails."
    );
}

#[test]
fn a_function_whose_signature_is_the_same_text_is_not_a_type_change() {
    let old = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[("a", "int")],
        None,
    )]);
    let new = make_snapshot(vec![make_function(
        "example.com/lib.F",
        &[("a", "int")],
        None,
    )]);
    assert!(run("MEMBER_TYPE_CHANGED", &old, &new).is_empty());
}

#[test]
fn an_alias_that_becomes_a_defined_type_is_flagged_even_with_the_same_type() {
    let old = make_snapshot(vec![make_type_alias("example.com/lib.U", "alias", "int")]);
    let new = make_snapshot(vec![make_type_alias("example.com/lib.U", "defined", "int")]);
    let findings = run("MEMBER_TYPE_CHANGED", &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(
        findings[0].message,
        "The type of the type alias U changed from alias of int to defined type int. Code that expects alias of int fails."
    );
}

#[test]
fn an_alias_that_stays_an_alias_is_not_a_type_change() {
    let old = make_snapshot(vec![make_type_alias("example.com/lib.U", "alias", "int")]);
    let new = make_snapshot(vec![make_type_alias("example.com/lib.U", "alias", "int")]);
    assert!(run("MEMBER_TYPE_CHANGED", &old, &new).is_empty());
}

/// A function that becomes a variable holding a function of the same signature can still be
/// called, but any package can now assign to it, so it is a kind change.
#[test]
fn a_function_that_becomes_a_variable_of_the_same_signature_is_flagged() {
    let old = package_page(
        "example.com/apidiff_funcvar",
        r##"<h3 id="Hello" data-kind="function"><span>func Hello</span></h3>
<div class="Documentation-declaration"><pre>func Hello(who []<a href="/builtin#string">string</a>) <a href="/builtin#string">string</a></pre></div>"##,
    );
    let new = package_page(
        "example.com/apidiff_funcvar",
        r##"<section class="Documentation-variables"><div class="Documentation-declaration"><pre><span id="Hello" data-kind="variable">var Hello = func(who []<a href="/builtin#string">string</a>) <a href="/builtin#string">string</a> {
	return &#34;hi&#34;
}</span></pre></div></section>"##,
    );
    let findings = html_findings(&[&old], &[&new]);
    assert!(
        findings
            .iter()
            .any(|f| f.rule == "OBJECT_KIND_CHANGED" && f.message.contains("variable")),
        "{findings:?}"
    );
}

/// A function that becomes a variable with a different result type still breaks its callers.
#[test]
fn a_function_that_becomes_a_variable_of_another_signature_is_flagged() {
    let old = package_page(
        "example.com/apidiff_funcvar",
        r##"<h3 id="Hello" data-kind="function"><span>func Hello</span></h3>
<div class="Documentation-declaration"><pre>func Hello(who []<a href="/builtin#string">string</a>) <a href="/builtin#string">string</a></pre></div>"##,
    );
    let new = package_page(
        "example.com/apidiff_funcvar",
        r##"<section class="Documentation-variables"><div class="Documentation-declaration"><pre><span id="Hello" data-kind="variable">var Hello = func(who []<a href="/builtin#string">string</a>) <a href="/builtin#int">int</a> {
	return 1
}</span></pre></div></section>"##,
    );
    let findings = html_findings(&[&old], &[&new]);
    assert!(
        findings.iter().any(|f| f.rule == "OBJECT_KIND_CHANGED"),
        "{findings:?}"
    );
}

#[test]
fn a_variable_that_becomes_a_constant_reports_its_old_and_new_kind() {
    let old = make_snapshot(vec![make_variable("example.com/lib.V", "int")]);
    let mut konst = make_symbol("example.com/lib.V", Kind::Constant, Some("example.com/lib"));
    konst.ty = Some(ty("int"));
    let new = make_snapshot(vec![konst]);
    let facts = &run("OBJECT_KIND_CHANGED", &old, &new)[0].facts;
    assert_eq!(facts.code, Code::DeclarationKindChanged);
    assert_eq!(facts.name, "V");
    assert_eq!(facts.before.as_deref(), Some("variable"));
    assert_eq!(facts.after.as_deref(), Some("constant"));
}

#[test]
fn a_variable_whose_type_changes_reports_its_old_and_new_type() {
    let old = make_snapshot(vec![make_variable("example.com/lib.V", "int")]);
    let new = make_snapshot(vec![make_variable("example.com/lib.V", "string")]);
    let facts = &run("MEMBER_TYPE_CHANGED", &old, &new)[0].facts;
    assert_eq!(facts.code, Code::TypeChanged);
    assert_eq!(facts.kind, "variable");
    assert_eq!(facts.name, "V");
    assert_eq!(facts.before.as_deref(), Some("int"));
    assert_eq!(facts.after.as_deref(), Some("string"));
}

/// The page of `example.com/apidiff_alias` with the type `Code` declared as the given text.
fn code_page(declaration: &str) -> String {
    package_page(
        "example.com/apidiff_alias",
        &format!(
            r##"<h3 id="Code" data-kind="type"><span>type Code</span></h3>
<div class="Documentation-declaration"><pre>{declaration}</pre></div>"##
        ),
    )
}

/// A defined type that becomes an alias is for review, not breaking.
#[test]
fn a_defined_type_that_becomes_an_alias_is_for_review() {
    let old = code_page(r##"type Code <a href="/builtin#int">int</a>"##);
    let new = code_page(r##"type Code = <a href="/builtin#int">int</a>"##);
    let findings = html_findings(&[&old], &[&new]);
    assert!(
        findings
            .iter()
            .any(|f| f.rule == "TYPE_DEFINITION_BECAME_ALIAS"
                && f.severity == breakdance::ir::rule::Severity::Review),
        "{findings:?}"
    );
    assert!(
        findings
            .iter()
            .all(|f| f.severity != breakdance::ir::rule::Severity::Breaking),
        "{findings:?}"
    );
}

/// A constraint interface that loses a term of its type set is breaking; one that gains a term is
/// not.
#[test]
fn a_constraint_interface_that_loses_a_term_is_flagged() {
    let page = |terms: &str| code_page(&format!("type Code interface {{\n\t{terms}\n}}"));
    let narrowed = html_findings(&[&page("~int | ~string")], &[&page("~int")]);
    assert!(
        narrowed
            .iter()
            .any(|f| f.rule == "INTERFACE_TYPE_SET_NARROWED"),
        "{narrowed:?}"
    );
    let widened = html_findings(&[&page("~int")], &[&page("~int | ~string")]);
    assert!(widened.is_empty(), "{widened:?}");
}
