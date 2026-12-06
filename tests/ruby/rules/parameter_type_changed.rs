//! The Ruby parameter type rule tests: a parameter whose declared type changes.

use super::fixtures::*;
use super::run::{messages, run};
use super_ast::languages::ruby::parser::adapt_html;

#[test]
fn a_changed_parameter_type_is_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "greet",
        ModelVisibility::Public,
        vec![typed(
            param("name", ModelParam::Positional, false),
            "Integer",
        )],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "greet",
        ModelVisibility::Public,
        vec![typed(
            param("name", ModelParam::Positional, false),
            "String",
        )],
    )]);
    assert_eq!(
        messages(&run("PARAMETER_TYPE_CHANGED", &old, &new)),
        ["public Method Client#greet parameter name changed type from Integer to String"]
    );
}

#[test]
fn an_unchanged_parameter_type_is_not_a_finding() {
    let same = || {
        snapshot(vec![method(
            "Client",
            "greet",
            ModelVisibility::Public,
            vec![typed(
                param("name", ModelParam::Positional, false),
                "String",
            )],
        )])
    };
    assert!(run("PARAMETER_TYPE_CHANGED", &same(), &same()).is_empty());
}

#[test]
fn a_parameter_type_changed_on_a_private_method_is_not_a_finding() {
    let old = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Private,
        vec![typed(
            param("name", ModelParam::Positional, false),
            "String",
        )],
    )]);
    let new = snapshot(vec![method(
        "Client",
        "run",
        ModelVisibility::Private,
        vec![typed(
            param("name", ModelParam::Positional, false),
            "Integer",
        )],
    )]);
    assert!(run("PARAMETER_TYPE_CHANGED", &old, &new).is_empty());
}

/// One YARD page of `class Client` with `greet(name)`, as the benchmark renders it on both sides.
/// The RBS signature that types `name` as `Integer` (old) or `String` (new) is in `sig/demo.rbs`,
/// which YARD does not read, so the two pages are identical.
const CLIENT_PAGE: &str = r#"<!DOCTYPE html>
<html>
<head><meta charset="utf-8"><title>Class: Client &mdash; Documentation by YARD 0.9.46</title></head>
<body>
<div id="content">
<h1>Class: Client</h1>
<dl><dt>Inherits:</dt><dd><span class="inheritName">Object</span></dd></dl>
<h2>Instance Method Details</h2>
<div class="method_details first">
<h3 class="signature first" id="greet-instance_method">#<strong>greet</strong>(name)
&nbsp;&#x21d2; <tt>Object</tt></h3>
<div class="docstring"><div class="docstring">Returns the name.</div></div>
</div>
</div>
</body>
</html>"#;

/// The benchmark case 22: `greet`'s parameter changes from `Integer` to `String` in the RBS
/// signature only. The YARD pages of both sides are identical, so the HTML cannot show the change.
#[test]
#[ignore = "IMPOSSIBLE_HTML: the type lives only in sig/demo.rbs, and YARD pages do not show it"]
fn an_rbs_only_parameter_type_narrowing_is_a_finding() {
    let old = adapt_html(&[CLIENT_PAGE]).unwrap();
    let new = adapt_html(&[CLIENT_PAGE]).unwrap();
    let found = run("PARAMETER_TYPE_CHANGED", &old, &new);
    assert!(
        messages(&found).iter().any(|m| m.contains("greet")),
        "{found:?}"
    );
}
