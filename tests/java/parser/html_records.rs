//! Record pages and nested type pages: components, final modifier and member placement.

use crate::common::*;
use crate::html_pages::{JAVA_LANG, page};
use serde_json::json;
use breakdance::languages::java::parser::adapt_html;
use breakdance::model::*;

#[test]
fn record_page_has_components_and_final_modifier() {
    let page = page(
        "demo",
        "Record Class Point",
        &format!(
            r#"<section class="class-description"><div class="block">A point.</div>
<div class="type-signature"><span class="modifiers">public record </span><span
class="element-name type-name-label">Point</span>(int&nbsp;x, <a href="{JAVA_LANG}/String.html"
title="class or interface in java.lang" class="external-link">String</a>&nbsp;label)
<span class="extends-implements">implements <a href="{JAVA_LANG}/Comparable.html"
title="class or interface in java.lang" class="external-link">Comparable</a>&lt;<a
href="Point.html" title="class in demo">Point</a>&gt;</span></div></section>
<section class="details"><ul class="details-list"><li><section class="constructor-details"
id="constructor-detail"><ul class="member-list"><li>
<section class="detail" id="&lt;init&gt;(int,java.lang.String)"><h3>Point</h3><div
class="horizontal-scroll"><div class="member-signature"><span
class="modifiers">public</span>&nbsp;<span class="element-name">Point</span><wbr><span
class="parameters">(int&nbsp;x, <a href="{JAVA_LANG}/String.html"
title="class or interface in java.lang"
class="external-link">String</a>&nbsp;label)</span></div></div></section></li></ul></section
></li></ul></section>"#
        ),
    );
    let s = adapt_html(&[&page]).unwrap();
    let p = get(&s, "demo.Point");
    assert_eq!(p.kind, Kind::Class);
    assert_eq!(p.ext["java_kind"], json!("record"));
    assert_eq!(p.modifiers, vec!["final"]);
    assert_eq!(p.supertypes[0].ty.text, "java.lang.Comparable<demo.Point>");
    assert!(
        p.supertypes
            .iter()
            .all(|st| st.ty.text != "java.lang.Record")
    );
    let x = get(&s, "demo.Point#x");
    assert_eq!(x.kind, Kind::Property);
    assert_eq!(x.ext["record_component"], json!(true));
    assert_eq!(x.visibility, Visibility::Public);
    assert_eq!(x.ty.as_ref().unwrap().text, "int");
    let ctor = get(&s, "demo.Point#<init>(int,java.lang.String)");
    assert_eq!(ctor.kind, Kind::Constructor);
    assert_eq!(
        ctor.signature.as_ref().unwrap().params[1]
            .ty
            .as_ref()
            .unwrap()
            .text,
        "java.lang.String"
    );
}

#[test]
fn nested_type_is_member_and_static_and_non_class_pages_are_skipped() {
    let nested = page(
        "demo",
        "Annotation Interface Holder.Tag",
        r#"<section class="class-description"><dl
        class="notes"><dt>Enclosing class:</dt><dd><code><a href="Holder.html"
        title="class in demo">Holder</a></code></dd></dl>
<div class="type-signature"><span class="modifiers">public static @interface </span><span
class="element-name type-name-label">Holder.Tag</span></div></section>"#,
    );
    let package_summary = page(
        "demo",
        "Package demo",
        r#"<section class="summary"><ul class="summary-list"></ul></section>"#,
    );
    let s = adapt_html(&[&package_summary, &nested]).unwrap();
    assert_eq!(s.symbols.len(), 1);
    let t = get(&s, "demo.Holder.Tag");
    assert_eq!(t.ext["nesting"], json!("MEMBER"));
    assert_eq!(t.modifiers, vec!["abstract", "static"]);
    assert!(adapt_html(&[&package_summary]).is_err());
}
