//! TypeScript parser tests: html members.

use crate::common::*;
use breakdance::model::*;

#[test]
fn html_namespace_members_use_their_namespace_as_owner() {
    let ns = html_page(&[], "Util", "Namespace Util", "");
    let helper = html_page(
        &["Util"],
        "helper",
        "Function helper",
        r##"<section class="tsd-panel"><ul class="tsd-signatures"><li><div class="tsd-signature"
>helper(x: number): number</div></li></ul></section>"##,
    );
    let s = html_snapshot(&[ns, helper]);
    let util = sym(&s, "Util");
    assert_eq!(util.kind, Kind::Other);
    assert_eq!(util.ext["ts_kind"], "namespace");
    let h = sym(&s, "Util.helper(number)");
    assert_eq!(h.parent.as_deref(), Some("Util"));
    assert_eq!(
        h.signature.as_ref().unwrap().returns.as_ref().unwrap().text,
        "number"
    );
}

#[test]
fn html_enum_members_and_const_variables() {
    let num = html_page(
        &[],
        "Num",
        "Enumeration Num",
        r##"<section class="tsd-panel tsd-member"><h3 id="a"><span>A</span></h3>
<div class="tsd-signature"><span class="tsd-kind-enum-member">A</span>: <span
class="tsd-signature-type">1</span></div></section>"##,
    );
    let limit = html_page(
        &[],
        "LIMIT",
        r#"Variable LIMIT<code class="tsd-tag">Const</code>"#,
        r##"<div class="tsd-signature"><span class="tsd-kind-variable">LIMIT</span>: <span
        class="tsd-signature-type">number</span> = 10</div>"##,
    );
    let s = html_snapshot(&[num, limit]);
    let a = sym(&s, "Num.A");
    assert_eq!(a.kind, Kind::EnumCase);
    assert_eq!(a.value.as_deref(), Some("1"));
    let l = sym(&s, "LIMIT");
    assert_eq!((l.kind, l.value.as_deref()), (Kind::Constant, Some("10")));
    assert_eq!(l.ty.as_ref().unwrap().text, "number");
}

#[test]
fn html_interface_call_and_index_signatures_are_kept() {
    let config = html_page(
        &[],
        "Config",
        "Interface Config",
        r##"<div class="tsd-signature"><span>interface</span> <span>Config</span> {<br/>
port: number;<br/>    (x: number): string;<br/>}</div>
<section class="tsd-panel"><ul class="tsd-signatures"><li class="tsd-index-signature"><div
class="tsd-signature">[key: string]: unknown</div></li></ul></section>
<section class="tsd-panel tsd-member"><h3 id="port"><code
class="tsd-tag">Readonly</code><span>port</span></h3>
<div class="tsd-signature"><span class="tsd-kind-property">port</span>: <span
class="tsd-signature-type">number</span></div></section>"##,
    );
    let s = html_snapshot(&[config]);
    let call = sym(&s, "Config#()(number)");
    assert_eq!(call.name, "()");
    assert_eq!(
        call.signature
            .as_ref()
            .unwrap()
            .returns
            .as_ref()
            .unwrap()
            .text,
        "string"
    );
    assert_eq!(call.ext["call_signature"], true);
    let index = sym(&s, "Config#[string]");
    assert_eq!(index.ext["ts_kind"], "index_signature");
    assert_eq!(index.ty.as_ref().unwrap().text, "unknown");
    assert_eq!(sym(&s, "Config#port").modifiers, vec!["readonly"]);
}

#[test]
fn html_object_literal_alias_printed_with_the_type_keyword_gives_its_members() {
    let alias = html_page(
        &[],
        "ObjAlias",
        "Type Alias ObjAlias",
        r##"<div class="tsd-signature"><span class="tsd-signature-keyword">type</span> <span
class="tsd-kind-type-alias">ObjAlias</span> <span class="tsd-signature-symbol">=</span> <span
class="tsd-signature-symbol">{</span><br/> <a class="tsd-kind-property" href="#a">a</a><span
class="tsd-signature-symbol">:</span> <span class="tsd-signature-type">string</span><span
class="tsd-signature-symbol">;</span><br/><span class="tsd-signature-symbol">}</span></div>"##,
    );
    let s = html_snapshot(&[alias]);
    let owner = sym(&s, "ObjAlias");
    assert_eq!(owner.ext["object_literal"], true);
    assert_eq!(owner.ty.as_ref().unwrap().text, "{ a: string;}");
    assert_eq!(sym(&s, "ObjAlias.a").ty.as_ref().unwrap().text, "string");
}

#[test]
fn html_interface_call_signatures_are_read_from_the_list_above_the_members() {
    let page = html_page(
        &[],
        "CallSig",
        "Interface CallSig",
        r##"<section class="tsd-panel"><ul class="tsd-signatures"><li class=""><div
class="tsd-signature tsd-anchor-link" id="callsig"><span class="tsd-kind-call-signature">CallSig</span>(<span
class="tsd-kind-parameter">a</span>: <span class="tsd-signature-type">string</span>): <span
class="tsd-signature-type">void</span></div><div class="tsd-description"><aside
class="tsd-sources"><ul><li>Defined in src/index.ts:9</li></ul></aside></div></li></ul></section>"##,
    );
    let s = html_snapshot(&[page]);
    let call = sym(&s, "CallSig#()(string)");
    assert_eq!(call.ext["call_signature"], true);
    assert_eq!(call.location.as_ref().unwrap().file, "src/index.ts");
}

#[test]
fn html_index_signatures_are_public_properties_named_by_their_key_type() {
    let page = html_page(
        &[],
        "Bag",
        "Interface Bag",
        r##"<section class="tsd-panel"><h4>Indexable</h4><ul class="tsd-signatures"><li
class="tsd-index-signature"><div class="tsd-signature">[key: string]: number</div></li></ul></section>"##,
    );
    let s = html_snapshot(&[page]);
    let index = sym(&s, "Bag#[string]");
    assert_eq!(
        (index.kind, index.name.as_str()),
        (Kind::Property, "[string]")
    );
    assert_eq!(index.visibility, Visibility::Public);
    assert_eq!(index.ext["ts_kind"], "index_signature");
}

#[test]
fn html_enum_with_the_const_label_is_const() {
    let heading = |title: &str| format!(r#"{title}<code class="tsd-tag">Const</code>"#);
    let konst = html_page(&[], "A", &heading("Enumeration A"), "");
    let plain = html_page(&[], "B", "Enumeration B", "");
    let s = html_snapshot(&[konst, plain]);
    assert!(sym(&s, "A").modifiers.contains(&"const".to_string()));
    assert!(!sym(&s, "B").modifiers.contains(&"const".to_string()));
}

#[test]
fn html_namespace_takes_the_file_of_its_first_member() {
    let ns = html_page(&[], "Util", "Namespace Util", "");
    let helper = html_page(
        &["Util"],
        "helper",
        "Function helper",
        r##"<section class="tsd-panel"><ul class="tsd-signatures"><li><div class="tsd-signature"
>helper(x: number): number</div><div class="tsd-description"><aside
class="tsd-sources"><ul><li>Defined in src/util.ts:4</li></ul></aside></div></li></ul></section>"##,
    );
    let s = html_snapshot(&[ns, helper]);
    let location = sym(&s, "Util").location.clone().unwrap();
    assert_eq!(
        (location.file.as_str(), location.line),
        ("src/util.ts", None)
    );
}
