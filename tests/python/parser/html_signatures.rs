//! Signatures, methods, properties and bases read from rendered HTML pages.

use crate::common::*;
use super_ast::languages::python::parser::adapt_html;
use super_ast::model::*;

const HTML_MARKER_PAGE: &str = r##"<html><body>
<div class="doc doc-object doc-module"><a id="pkg"></a><h1 id="pkg_1">pkg</h1>
<div class="doc doc-contents first"><div class="doc doc-children">
<div class="doc doc-object doc-function">
<h2 id="pkg.last" class="doc doc-heading"><code
class="highlight language-python">last(a, /)</code></h2>
<div class="doc doc-contents "></div></div>
<div class="doc doc-object doc-function">
<h2 id="pkg.last_default" class="doc doc-heading"><code
class="highlight language-python">last_default(a, b=1, /)</code></h2>
<div class="doc doc-contents "></div></div>
<div class="doc doc-object doc-function">
<h2 id="pkg.middle" class="doc doc-heading"><code
class="highlight language-python">middle(a, /, b)</code></h2>
<div class="doc doc-contents "></div></div>
<div class="doc doc-object doc-function">
<h2 id="pkg.none" class="doc doc-heading"><code
class="highlight language-python">none(a, b)</code></h2>
<div class="doc doc-contents "></div></div>
</div></div></div></body></html>"##;

#[test]
fn html_signature_recovers_a_trailing_positional_only_marker() {
    let s = adapt_html(&[HTML_MARKER_PAGE]).unwrap();
    let last = get(&s, "pkg.last");
    assert_eq!(last.signature.as_ref().unwrap().params.len(), 1);
    assert_eq!(param(last, 0).kind, ParamKind::PositionalOnly);
    let last_default = get(&s, "pkg.last_default");
    assert_eq!(param(last_default, 0).kind, ParamKind::PositionalOnly);
    assert_eq!(param(last_default, 1).kind, ParamKind::PositionalOnly);
    assert_eq!(param(last_default, 1).default.as_deref(), Some("1"));
    let middle = get(&s, "pkg.middle");
    assert_eq!(param(middle, 0).kind, ParamKind::PositionalOnly);
    assert_eq!(param(middle, 1).kind, ParamKind::Positional);
    let none = get(&s, "pkg.none");
    assert_eq!(param(none, 0).kind, ParamKind::Positional);
    assert_eq!(param(none, 1).kind, ParamKind::Positional);
}

#[test]
fn html_signature_gives_kinds_defaults_and_return_type() {
    let s = adapt_html(&[HTML_PAGE]).unwrap();
    let pos = get(&s, "pkg.pos");
    assert_eq!(param(pos, 0).kind, ParamKind::PositionalOnly);
    assert_eq!(param(pos, 0).ty.as_ref().unwrap().text, "int");
    assert_eq!(param(pos, 1).kind, ParamKind::Positional);
    assert_eq!(param(pos, 1).default.as_deref(), Some("None"));
    assert!(param(pos, 1).optional);
    assert_eq!(param(pos, 2).kind, ParamKind::KeywordOnly);
    assert_eq!(param(pos, 2).default.as_deref(), Some("1.5"));
    assert_eq!(
        pos.signature
            .as_ref()
            .unwrap()
            .returns
            .as_ref()
            .unwrap()
            .text,
        "str"
    );
}

#[test]
fn html_signature_gives_variadic_kinds() {
    let s = adapt_html(&[HTML_PAGE]).unwrap();
    let spread = get(&s, "pkg.spread");
    assert_eq!(param(spread, 0).kind, ParamKind::Positional);
    assert_eq!(param(spread, 1).kind, ParamKind::Variadic);
    assert_eq!(param(spread, 1).ty.as_ref().unwrap().text, "int");
    assert_eq!(param(spread, 2).kind, ParamKind::KeywordOnly);
    assert_eq!(param(spread, 2).default.as_deref(), Some("'x'"));
    assert_eq!(param(spread, 3).kind, ParamKind::KeywordVariadic);
}
