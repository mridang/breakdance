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
        .find(|x| x.id == "Demo\\Lib\\Transport::send()")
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
        .find(|x| x.id == "Demo\\Lib\\Client::__construct()")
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
        .find(|x| x.id == "Demo\\Lib\\Response::__construct()")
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
        .find(|x| x.id == "Demo\\Lib\\Client::a()")
        .expect("method a");
    assert!(
        a.modifiers.iter().any(|m| m == "static"),
        "{:?}",
        a.modifiers
    );
}

#[test]
fn html_method_id_keeps_the_declared_case() {
    let page = class_page("Demo-Lib-Transport", "interface", SEND);
    let s = adapt_html(&[&page]).unwrap();
    assert!(
        s.symbols
            .iter()
            .any(|x| x.id == "Demo\\Lib\\Transport::send()")
    );
}

/// A `ClassBecomingReadonly` page with the public property `$mutableToReadonlyThroughClass` of
/// type `int`. The class-level `readonly` of the new side is not on the page, so both sides read
/// the same.
fn class_readonly_page() -> String {
    class_page(
        "Demo-Lib-ClassBecomingReadonly",
        "class",
        r#"<article class="phpdocumentor-element -property -public">
<h4 class="phpdocumentor-element__name"
id="property_mutableToReadonlyThroughClass">$mutableToReadonlyThroughClass<a
href="classes/Demo-Lib-ClassBecomingReadonly.html#property_mutableToReadonlyThroughClass"
class="headerlink"></a></h4>
<code class="phpdocumentor-code phpdocumentor-signature"><span
class="phpdocumentor-signature__visibility">public</span> <span
class="phpdocumentor-signature__type">int</span> <span
class="phpdocumentor-signature__name">$mutableToReadonlyThroughClass</span></code>
</article>"#,
    )
}

/// The property `$mutableToReadonlyThroughClass` becomes readonly because its class is declared
/// `readonly` on the new side. The class header renders no modifier on either side.
#[test]
#[ignore = "class-level readonly is not on the page"]
fn a_property_that_becomes_readonly_through_its_class_is_breaking() {
    let page = class_readonly_page();
    let findings = html_findings(&[&page], &[&page]);
    assert!(
        breaking_about(&findings, "mutableToReadonlyThroughClass"),
        "{findings:?}"
    );
}

#[test]
fn html_parameter_type_is_read_from_the_return_type_class_of_phpdocumentor_3_8() {
    let member = r#"<article class="phpdocumentor-element -method -public">
<h4 class="phpdocumentor-element__name" id="method_run">run()<a
href="classes/Demo-Lib-Client.html#method_run" class="headerlink"></a></h4>
<code class="phpdocumentor-code phpdocumentor-signature"><span
class="phpdocumentor-signature__visibility">public</span> <span
class="phpdocumentor-signature__name">run</span><span>(</span><span
class="phpdocumentor-signature__argument"><span
class="phpdocumentor-signature__argument__return-type">int&nbsp;</span><span
class="phpdocumentor-signature__argument__name">$x</span></span><span>)</span></code>
</article>"#;
    let page = class_page("Demo-Lib-Client", "class", member);
    let s = adapt_html(&[&page]).unwrap();
    let run = s
        .symbols
        .iter()
        .find(|x| x.id == "Demo\\Lib\\Client::run()")
        .expect("method run");
    let p = &run.signature.as_ref().unwrap().params[0];
    assert_eq!(p.ty.as_ref().unwrap().text, "int");
}
