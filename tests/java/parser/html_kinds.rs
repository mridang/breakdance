//! Enum and annotation pages: constants, element defaults and implicit supertypes.

use crate::common::*;
use crate::html_pages::page;
use serde_json::json;
use breakdance::languages::java::parser::adapt_html;
use breakdance::model::*;

#[test]
fn enum_page_has_constants_and_implicit_superclass() {
    let page = page(
        "demo",
        "Enum Class Color",
        r#"<section class="class-description"><div class="block">Colours.</div>
<div class="type-signature"><span class="modifiers">public enum </span><span class="element-name \
type-name-label">Color</span></div></section>
<section class="details"><ul class="details-list"><li><section class="constant-details"
id="enum-constant-detail"><ul class="member-list">
<li><section class="detail" id="RED"><h3>RED</h3><div class="horizontal-scroll"><div
class="member-signature"><span class="modifiers">public static final</span>&nbsp;<span
class="return-type"><a href="Color.html" title="enum class in demo">Color</a></span>&nbsp;<span
class="element-name">RED</span></div><div class="block">Red.</div></div></section></li>
<li><section class="detail" id="GREEN"><h3>GREEN</h3><div class="horizontal-scroll"><div
class="member-signature"><span class="modifiers">public static final</span>&nbsp;<span
class="return-type"><a href="Color.html" title="enum class in demo">Color</a></span>&nbsp;<span
class="element-name">GREEN</span></div></div></section></li>
</ul></section></li></ul></section>"#,
    );
    let s = adapt_html(&[&page]).unwrap();
    let e = get(&s, "demo.Color");
    assert_eq!(e.kind, Kind::Enum);
    assert_eq!(e.visibility, Visibility::Public);
    assert_eq!(e.docs.as_deref(), Some("Colours."));
    assert!(e.supertypes.is_empty());
    assert_eq!(e.ext["superclass"], json!("java.lang.Enum<demo.Color>"));
    assert!(omits(e).contains(&"enum_sealed".to_string()));
    let green = get(&s, "demo.Color#GREEN");
    assert_eq!(green.kind, Kind::EnumCase);
    assert_eq!(green.ext["ordinal"], json!(1));
    assert_eq!(green.ty.as_ref().unwrap().text, "demo.Color");
    assert_eq!(green.visibility, Visibility::Public);
    assert_eq!(green.modifiers, vec!["static", "final"]);
}

#[test]
fn annotation_page_has_element_defaults_and_implicit_supertype() {
    let page = page(
        "demo",
        "Annotation Interface Level",
        r#"<section class="class-description"><div class="block">Levels.</div>
<div class="type-signature"><span class="modifiers">public @interface </span><span
class="element-name type-name-label">Level</span></div></section>
<section class="details" id="annotation-interface-element-detail"><section
class="member-details"><ul class="member-list"><li>
<section class="detail" id="value()"><h3>value</h3><div class="horizontal-scroll"><div
class="member-signature"><span class="return-type">int</span>&nbsp;<span
class="element-name">value</span></div>
<div class="block">The level.</div><dl
class="notes"><dt>Default:</dt><dd>1</dd></dl></div></section></li></ul></section></section>"#,
    );
    let s = adapt_html(&[&page]).unwrap();
    let a = get(&s, "demo.Level");
    assert_eq!(a.kind, Kind::Annotation);
    assert_eq!(a.modifiers, vec!["abstract"]);
    assert_eq!(a.supertypes[0].ty.text, "java.lang.annotation.Annotation");
    let v = get(&s, "demo.Level#value()");
    assert_eq!(v.kind, Kind::Method);
    assert_eq!(v.visibility, Visibility::Public);
    assert_eq!(v.modifiers, vec!["abstract"]);
    assert_eq!(v.value.as_deref(), Some("1"));
    assert_eq!(v.docs.as_deref(), Some("The level."));
}
