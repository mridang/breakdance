//! Checks how the HTML reading shapes multi-line, constant, interface and malformed declarations.

use crate::common::*;
use super_ast::go::parser::{adapt, adapt_html};

#[test]
fn html_multi_line_entries_stay_whole() {
    let page = r#"<html><head><title>p package - ex.com/m/p - Go Packages</title></head><body>
<section class="Documentation-variables"><pre>var (
	V9  interface{}
	V10 interface {
		M2()
		M()
	}
)</pre></section></body></html>"#;
    let s = adapt_html(&[page]).unwrap();
    let v10 = find(&s, "ex.com/m/p.V10").ty.as_ref().unwrap();
    assert_eq!(v10.text, "interface { M2() M() }");
    assert!(find(&s, "ex.com/m/p.V9").ty.is_some());
}

#[test]
fn html_signed_untyped_constant_is_untyped() {
    let page = r#"<html><head><title>p package - ex.com/m/p - Go Packages</title></head><body>
<section class="Documentation-constants"><pre>const (
	C1 = "1"
	C2 = -1
	C3 = +2.5
)</pre></section></body></html>"#;
    let s = adapt_html(&[page]).unwrap();
    let ty = |id: &str| find(&s, id).ty.as_ref().unwrap().text.clone();
    assert_eq!(ty("ex.com/m/p.C1"), "untyped string");
    assert_eq!(ty("ex.com/m/p.C2"), "untyped int");
    assert_eq!(ty("ex.com/m/p.C3"), "untyped float");
}

#[test]
fn html_interface_method_names_are_not_qualified() {
    let page = r#"<html><head><title>p package - ex.com/m/p - Go Packages</title></head><body>
<section class="Documentation-variables"><pre>var V11 interface{ M(<a href="/builtin#int">int</a>) }</pre></section></body></html>"#;
    let s = adapt_html(&[page]).unwrap();
    assert_eq!(
        find(&s, "ex.com/m/p.V11").ty.as_ref().unwrap().text,
        "interface{ M(int) }"
    );
}

#[test]
fn html_unexported_type_chain_is_not_in_the_page() {
    let page = r#"<html><head><title>p package - ex.com/m/p - Go Packages</title></head><body>
<section class="Documentation-variables"><pre>var Z w</pre></section></body></html>"#;
    let s = adapt_html(&[page]).unwrap();
    let ty = find(&s, "ex.com/m/p.Z").ty.clone().unwrap();
    assert_eq!(ty.text, "ex.com/m/p.w");
    assert!(s.symbols.iter().all(|x| x.id != ty.text));
}

#[test]
fn html_interface_satisfaction_is_not_modelled() {
    let page = r#"<html><head><title>p package - ex.com/m/p - Go Packages</title></head><body>
<h3 id="I" data-kind="type">type I</h3>
<pre>type I interface{ M() }</pre>
<h3 id="S" data-kind="type">type S</h3>
<pre>type S struct{}</pre></body></html>"#;
    let s = adapt_html(&[page]).unwrap();
    assert!(find(&s, "ex.com/m/p.S").supertypes.is_empty());
}

#[test]
fn html_without_an_import_path_errors() {
    assert!(adapt_html(&["<html><head><title>x</title></head></html>"]).is_err());
    assert!(adapt_html(&[]).is_err());
}

#[test]
fn malformed_input_errors() {
    assert!(adapt("not json").is_err());
    assert!(adapt("{}").is_err());
    assert!(adapt(r#"{"packages":[{"name":"x"}]}"#).is_err());
}
