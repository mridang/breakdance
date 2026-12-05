//! HTML pages: interface methods, constructors and optional parameters.

use super::*;

#[test]
fn html_interface_method_is_abstract_and_typed_from_the_signature() {
    let page = class_page("Demo-Lib-Transport", "interface", SEND);
    let s = adapt_html(&[&page]).unwrap();
    assert_eq!(
        s.source.format_version.as_deref(),
        Some("phpdocumentor-html")
    );
    let send = s
        .symbols
        .iter()
        .find(|x| x.id == "demo\\lib\\transport::send()")
        .expect("send symbol");
    assert_eq!(send.ext["abstract"], true);
    let sig = send.signature.as_ref().unwrap();
    assert_eq!(sig.params[0].name, "path");
    assert_eq!(sig.params[0].ty.as_ref().unwrap().text, "string");
}

#[test]
fn html_constructor_without_a_declared_return_has_none() {
    let ctor = r#"<article class="phpdocumentor-element -method -public">
<h4 class="phpdocumentor-element__name" id="method___construct">__construct()<a
href="classes/Demo-Lib-Client.html#method___construct" class="headerlink"></a></h4>
<code class="phpdocumentor-code phpdocumentor-signature"><span
class="phpdocumentor-signature__visibility">public</span> <span
class="phpdocumentor-signature__name">__construct</span><span>(</span><span>)</span><span
> : </span><span class="phpdocumentor-signature__response_type">mixed</span></code>
</article>"#;
    let page = class_page("Demo-Lib-Client", "class", ctor);
    let s = adapt_html(&[&page]).unwrap();
    let c = s
        .symbols
        .iter()
        .find(|x| x.id == "demo\\lib\\client::__construct()")
        .expect("constructor");
    assert!(c.signature.as_ref().unwrap().returns.is_none());
}

#[test]
fn html_optional_parameter_keeps_its_default() {
    let member = r#"<article class="phpdocumentor-element -method -public">
<h4 class="phpdocumentor-element__name" id="method___construct">__construct()<a
href="classes/Demo-Lib-Response.html#method___construct" class="headerlink"></a></h4>
<code class="phpdocumentor-code \ phpdocumentor-signature"><span
class="phpdocumentor-signature__visibility">public</span> <span \
class="phpdocumentor-signature__name">__construct</span><span>(</span><span
class="phpdocumentor-signature__argument"><span>[</span><span
class="phpdocumentor-signature__argument__type">int&nbsp;</span><span
class="phpdocumentor-signature__argument__name">$status</span><span> = </span><span>200</span><span
>]</span></span><span>)</span></code>
</article>"#;
    let page = class_page("Demo-Lib-Response", "class", member);
    let s = adapt_html(&[&page]).unwrap();
    let c = s
        .symbols
        .iter()
        .find(|x| x.id == "demo\\lib\\response::__construct()")
        .expect("constructor");
    let p = &c.signature.as_ref().unwrap().params[0];
    assert!(p.optional);
    assert_eq!(p.default.as_deref(), Some("200"));
    assert_eq!(p.ty.as_ref().unwrap().text, "int");
}

#[test]
fn html_member_flags_survive_a_name_that_appears_in_the_flag_words() {
    let member = r#"<article class="phpdocumentor-element -method -public">
<h4 class="phpdocumentor-element__name" id="method_a">a()<a
href="classes/Demo-Lib-Client.html#method_a" class="headerlink"></a></h4>
<code class="phpdocumentor-code phpdocumentor-signature"><span
class="phpdocumentor-signature__visibility">public static</span> <span
class="phpdocumentor-signature__name">a</span><span>(</span><span>)</span></code>
</article>"#;
    let page = class_page("Demo-Lib-Client", "class", member);
    let s = adapt_html(&[&page]).unwrap();
    let a = s
        .symbols
        .iter()
        .find(|x| x.id == "demo\\lib\\client::a()")
        .expect("method a");
    assert!(
        a.modifiers.iter().any(|m| m == "static"),
        "{:?}",
        a.modifiers
    );
}

#[test]
fn html_method_id_is_lowercase_because_its_name_has_no_case() {
    let page = class_page("Demo-Lib-Transport", "interface", SEND);
    let s = adapt_html(&[&page]).unwrap();
    assert!(
        s.symbols
            .iter()
            .any(|x| x.id == "demo\\lib\\transport::send()")
    );
    assert!(!s.symbols.iter().any(|x| x.id.contains("Demo")));
}
