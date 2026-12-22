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
        "The type of the defined type U changed from alias of int to defined type int. Code that expects alias of int fails."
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

/// The page of `example.com/apidiff_var` with the package variable `Limit` set to `value`.
fn limit_page(value: &str) -> String {
    package_page(
        "example.com/apidiff_var",
        &format!(
            r##"<section class="Documentation-variables"><div class="Documentation-declaration"><pre><span id="Limit" data-kind="variable">var Limit = {value}</span></pre></div></section>"##
        ),
    )
}

/// Only the initial value of a variable changed: no caller's code stops compiling, and the Go 1
/// promise does not cover what a variable holds, so nothing is reported.
#[test]
fn a_variable_whose_initial_value_changes_is_not_flagged() {
    let findings = html_findings(&[&limit_page("1")], &[&limit_page("2")]);
    assert!(findings.is_empty(), "{findings:?}");
}

/// The page of `example.com/apidiff_wide` with a generic function whose type parameter has the
/// given constraint.
fn widen_page(constraint: &str) -> String {
    package_page(
        "example.com/apidiff_wide",
        &format!(
            r##"<h3 id="Widen" data-kind="function"><span>func Widen</span></h3>
<div class="Documentation-declaration"><pre>func Widen[T {constraint}](v T) T</pre></div>"##
        ),
    )
}

/// A type set that only gains terms admits every type the old one did, so it is compatible. One
/// that loses a term is still reported.
#[test]
fn a_type_set_that_gains_a_term_is_not_flagged_and_one_that_loses_a_term_is() {
    let wider = html_findings(&[&widen_page("~int")], &[&widen_page("~int | ~string")]);
    assert!(wider.is_empty(), "{wider:?}");
    let narrower = html_findings(&[&widen_page("~int | ~string")], &[&widen_page("~int")]);
    assert!(
        narrower.iter().any(|f| f.rule == "API_CHANGED"),
        "{narrower:?}"
    );
}

/// The pages of a type `Moved` of `example.com/apidiff_moved` with a field and a method. When
/// `moved` is set the type lives in `newhome`, and `Moved` is an alias of it that keeps the field
/// and the method reachable.
fn moved_pages(moved: bool) -> Vec<String> {
    let body = r##"<div class="Documentation-type">
<h4 id="Moved" data-kind="type"><span>type Moved</span></h4>
<div class="Documentation-declaration"><pre>type Moved struct {
<span id="Moved.Name" data-kind="field">	Name <a href="/builtin#string">string</a>
</span>}</pre></div>
<div class="Documentation-typeMethod">
<h4 id="Moved.Hello" data-kind="method"><span>func (m Moved) Hello</span></h4>
<div class="Documentation-declaration"><pre>func (m <a href="#Moved">Moved</a>) Hello()</pre></div>
</div>
</div>"##;
    match moved {
        false => vec![package_page("example.com/apidiff_moved", body)],
        true => vec![
            package_page(
                "example.com/apidiff_moved",
                r##"<div class="Documentation-type">
<h4 id="Moved" data-kind="type"><span>type Moved</span></h4>
<div class="Documentation-declaration"><pre>type Moved = <a href="/example.com/apidiff_moved/newhome#Moved">newhome.Moved</a></pre></div>
</div>"##,
            ),
            package_page("example.com/apidiff_moved/newhome", body),
        ],
    }
}

/// A type moved to another package, with an alias left behind in the old one, keeps every use of
/// the old name compiling, so neither the change of kind nor the members are reported.
#[test]
fn a_type_moved_behind_an_alias_is_not_flagged() {
    let old = moved_pages(false);
    let new = moved_pages(true);
    let old: Vec<&str> = old.iter().map(String::as_str).collect();
    let new: Vec<&str> = new.iter().map(String::as_str).collect();
    let findings = html_findings(&old, &new);
    assert!(findings.is_empty(), "{findings:?}");
}

/// The page of `example.com/apidiff_infer` with the variable `V` declared as the given text.
fn variable_page(declaration: &str) -> String {
    package_page(
        "example.com/apidiff_infer",
        &format!(
            r##"<section class="Documentation-variables"><div class="Documentation-declaration"><pre><span id="V" data-kind="variable">{declaration}</span></pre></div></section>"##
        ),
    )
}

/// The page of `example.com/apidiff_infer` with the type `Cb` declared as the given text.
fn callback_page(declaration: &str) -> String {
    package_page(
        "example.com/apidiff_infer",
        &format!(
            r##"<h3 id="Cb" data-kind="type"><span>type Cb</span></h3>
<div class="Documentation-declaration"><pre>{declaration}</pre></div>"##
        ),
    )
}

/// A variable that names the type its literal already gives it is the same variable.
#[test]
fn a_variable_that_names_the_type_of_its_literal_is_not_a_type_change() {
    for (before, after) in [
        ("var V = 1", "var V int = 1"),
        ("var V = 1.5", "var V float64 = 1.5"),
        ("var V = &#34;s&#34;", "var V string = &#34;s&#34;"),
        ("var V = true", "var V bool = true"),
        (
            "var V = [2]<a href=\"/builtin#int\">int</a>{}",
            "var V [2]<a href=\"/builtin#int\">int</a> = [2]<a href=\"/builtin#int\">int</a>{}",
        ),
    ] {
        let findings = html_findings(&[&variable_page(before)], &[&variable_page(after)]);
        assert!(findings.is_empty(), "{before}: {findings:?}");
    }
}

/// A variable whose literal gives it another type has changed type.
#[test]
fn a_variable_whose_literal_gives_another_type_is_a_type_change() {
    for (before, after) in [
        ("var V = 1", "var V = &#34;s&#34;"),
        ("var V = 1", "var V = 1.5"),
        (
            "var V = [2]<a href=\"/builtin#int\">int</a>{}",
            "var V = [3]<a href=\"/builtin#int\">int</a>{}",
        ),
        (
            "var V = []<a href=\"/builtin#int\">int</a>{}",
            "var V = []<a href=\"/builtin#string\">string</a>{}",
        ),
    ] {
        let findings = html_findings(&[&variable_page(before)], &[&variable_page(after)]);
        assert!(
            findings.iter().any(|f| f.rule == "MEMBER_TYPE_CHANGED"),
            "{before} -> {after}: {findings:?}"
        );
    }
}

/// A constant that becomes typed is still a change of its type.
#[test]
fn a_constant_that_becomes_typed_is_still_a_type_change() {
    let page = |declaration: &str| {
        package_page(
            "example.com/apidiff_infer",
            &format!(
                r##"<section class="Documentation-constants"><div class="Documentation-declaration"><pre><span id="V" data-kind="constant">{declaration}</span></pre></div></section>"##
            ),
        )
    };
    let findings = html_findings(&[&page("const V = 1")], &[&page("const V int = 1")]);
    assert!(
        findings.iter().any(|f| f.rule == "MEMBER_TYPE_CHANGED"),
        "{findings:?}"
    );
}

/// The names of the parameters of a func type are not part of the type.
#[test]
fn a_renamed_parameter_of_a_func_type_is_not_a_type_change() {
    let int = "<a href=\"/builtin#int\">int</a>";
    let old = callback_page(&format!("type Cb func(a {int}) (n {int})"));
    let new = callback_page(&format!("type Cb func(b {int}) (m {int})"));
    let findings = html_findings(&[&old], &[&new]);
    assert!(findings.is_empty(), "{findings:?}");
}

/// A func type whose parameter type or result changes is a type change, names aside.
#[test]
fn a_changed_parameter_type_of_a_func_type_is_a_type_change() {
    let int = "<a href=\"/builtin#int\">int</a>";
    let string = "<a href=\"/builtin#string\">string</a>";
    let old = callback_page(&format!("type Cb func(a {int})"));
    for new in [
        format!("type Cb func(a {string})"),
        format!("type Cb func(b {string})"),
        format!("type Cb func(a {int}, b {int})"),
        format!("type Cb func(a {int}) {int}"),
    ] {
        let findings = html_findings(&[&old], &[&callback_page(&new)]);
        assert!(
            findings.iter().any(|f| f.rule == "MEMBER_TYPE_CHANGED"),
            "{new}: {findings:?}"
        );
    }
}

/// A variable whose type the page does not show, because its value is a call or an expression, is
/// not reported when it changes to or from a declaration that names a type.
#[test]
fn a_variable_whose_type_is_not_shown_is_not_a_type_change() {
    for (before, after) in [
        ("var V = Box{}", "var V = NewBox()"),
        ("var V = NewBox()", "var V = Box{}"),
        (
            "var V = 5 * time.Second",
            "var V time.Duration = 5 * time.Second",
        ),
        ("var V = New()", "var V int = 1"),
    ] {
        let findings = html_findings(&[&variable_page(before)], &[&variable_page(after)]);
        assert!(findings.is_empty(), "{before} -> {after}: {findings:?}");
    }
}
