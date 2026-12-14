//! The Ruby parameter type rule tests: a parameter whose declared type changes.

use super::fixtures::*;
use super::run::{messages, run};
use breakdance::languages::ruby::parser::adapt_html;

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
        [
            "The parameter name of the method greet changed from Integer to String. Code written for the old type can fail."
        ]
    );
    let found = run("PARAMETER_TYPE_CHANGED", &old, &new);
    let fact = &found[0].facts;
    assert_eq!(fact.code, Code::ParameterTypeChanged);
    assert_eq!(
        (fact.kind.as_str(), fact.name.as_str()),
        ("method", "greet")
    );
    assert_eq!(fact.owner.as_deref(), Some("Client"));
    assert_eq!(fact.parameter.as_deref(), Some("name"));
    assert_eq!(fact.before.as_deref(), Some("Integer"));
    assert_eq!(fact.after.as_deref(), Some("String"));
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

/// One YARD page of `Demo::Client`, as `yard doc` writes it when it reads `sig/demo.rbs`: `greet`'s
/// heading has no parameter list, and its RBS parameter type shows as an unnamed `@param` tag. The
/// benchmark's old side types it `Integer`, its new side `String`.
fn client_page(param: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html>
<head><meta charset="utf-8"><title>Class: Demo::Client &mdash; Documentation by YARD 0.9.46</title></head>
<body>
<div id="content">
<h1>Class: Demo::Client</h1>
<h2>Instance Method Details</h2>
<div class="method_details first">
<h3 class="signature first" id="greet-instance_method">#<strong>greet</strong>
&nbsp;&#x21d2; <tt>String</tt></h3>
<div class="docstring"><div class="discussion"></div></div>
<div class="tags">
<p class="tag_title">Parameters:</p>
<ul class="param"><li><span class='name'></span><span class='type'>(<tt>{param}</tt>)</span></li></ul>
<p class="tag_title">Returns:</p>
<ul class="return"><li><span class='type'>(<tt>String</tt>)</span></li></ul>
</div>
</div>
</div>
</body>
</html>"#
    )
}

/// The benchmark case 22: `greet`'s parameter changes from `Integer` to `String` in the RBS
/// signature, which YARD shows as the type of the unnamed parameter.
#[test]
fn an_rbs_only_parameter_type_narrowing_is_a_finding() {
    let old = adapt_html(&[&client_page("Integer")]).unwrap();
    let new = adapt_html(&[&client_page("String")]).unwrap();
    let found = run("PARAMETER_TYPE_CHANGED", &old, &new);
    assert!(
        messages(&found).iter().any(|m| m.contains("greet")),
        "{found:?}"
    );
}
