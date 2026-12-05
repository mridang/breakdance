//! Defaults and constant values read from a phpDocumentor HTML page: `\null` keywords and integer
//! expressions are read as the value PHP gives them.

use super::super::*;

/// The HTML of a public constant `K` whose shown default is `default`.
fn constant(default: &str) -> String {
    format!(
        r#"<article class="phpdocumentor-element -constant -public">
<h4 class="phpdocumentor-element__name" id="constant_K">K<a
href="classes/Demo-Lib-C.html#constant_K" class="headerlink"></a></h4>
<code class="phpdocumentor-code phpdocumentor-signature"><span
class="phpdocumentor-signature__visibility">public</span> <span
class="phpdocumentor-signature__name">K</span><span> = </span><span
class="phpdocumentor-signature__default-value">{default}</span></code>
</article>"#
    )
}

/// The value text of constant `K` of class `Demo\Lib\C` read from a page with the given default.
fn value_of_k(default: &str) -> Option<String> {
    let page = class_page("Demo-Lib-C", "class", &constant(default));
    let s = adapt_html(&[&page]).unwrap();
    sym(&s, "demo\\lib\\c::K").value.clone()
}

#[test]
fn html_null_keyword_with_namespace_slash_is_null() {
    assert_eq!(value_of_k("\\null").as_deref(), Some("null"));
}

#[test]
fn html_integer_expression_default_is_its_value() {
    assert_eq!(value_of_k("101 + 5").as_deref(), Some("106"));
}

#[test]
fn html_integer_expression_respects_multiplication_first() {
    assert_eq!(value_of_k("2 + 3 * 4").as_deref(), Some("14"));
}

#[test]
fn html_quoted_expression_stays_text() {
    let value = value_of_k("'101 + 5'").unwrap();
    assert!(
        value.contains("101 + 5") && !value.contains("106"),
        "{value}"
    );
}
