//! HTML constructors, deprecation, property kinds and abstract members.

use crate::common::*;
use breakdance::model::*;
use serde_json::json;

#[test]
fn html_constructor_modifier_deprecation_and_property_kinds() {
    let class = page(
        API_DESC,
        r#"<h1><span class="kind-class">Api</span> class</h1>
<section class="summary offset-anchor" id="constructors"><dl class="constructor-summary-list">
<dt id="Api.empty" class="callable"><span class="name"><a
href="../demo_lib/Api/Api.empty.html">Api.empty</a></span><span class="signature">()</span></dt>
<dd>Empty.<div class="constructor-modifier features">factory</div></dd></dl></section>
<section class="summary offset-anchor" id="instance-methods"><h2>Methods</h2><dl class="callables">
<dt id="old" class="callable"><span class="name deprecated"><a class="deprecated"
href="../demo_lib/Api/old.html">old</a></span><span class="signature">() <span
class="returntype parameter">&#8594; void</span></span></dt>
<dd>Old.</dd></dl></section>
<section class="summary offset-anchor" id="instance-properties"><h2>Properties</h2><dl
class="properties">
<dt id="count" class="property"><span class="name"><a
href="../demo_lib/Api/count.html">count</a></span> <span class="signature">&#8594; int</span></dt>
<dd>Read only.</dd>
<dt id="value" class="property"><span class="name"><a
href="../demo_lib/Api/value.html">value</a></span> <span class="signature">&#8596; int</span></dt>
<dd>Read write.<div class="features"><span class="feature">getter/setter pair</span></div></dd>
<dt id="store" class="property"><span class="name"><a
href="../demo_lib/Api/store.html">store</a></span> <span
class="signature">&#8594; String</span></dt>
<dd>Final.<div class="features"><span class="feature">final</span></div></dd></dl></section>"#,
    );
    let s = snap(&[library(""), class]);
    let id = "package:demo_lib/demo_lib.dart#Api";
    let empty = get(&s, &format!("{id}.empty"));
    assert_eq!(empty.kind, Kind::Constructor);
    assert_eq!(empty.ext["ctorKind"], json!("factory"));
    assert!(get(&s, &format!("{id}.old")).deprecated.is_some());
    assert_eq!(get(&s, &format!("{id}.count")).kind, Kind::Property);
    let value = get(&s, &format!("{id}.value"));
    assert_eq!(value.kind, Kind::Field);
    assert_eq!(value.ty.as_ref().unwrap().text, "int");
    assert_eq!(get(&s, &format!("{id}.store")).kind, Kind::Field);
}

#[test]
fn html_abstract_members_carry_the_abstract_modifier() {
    let class = page(
        API_DESC,
        r#"<h1><span class="kind-class">Api</span> class</h1>
<section class="summary offset-anchor" id="instance-methods"><dl class="callables">
<dt id="run" class="callable"><span class="name"><a
href="../demo_lib/Api/run.html">run</a></span><span class="signature">() <span
class="returntype parameter">&#8594; void</span></span></dt>
<dd>Run.<div class="features"><span class="feature">abstract</span></div></dd>
<dt id="stop" class="callable"><span class="name"><a
href="../demo_lib/Api/stop.html">stop</a></span><span class="signature">() <span
class="returntype parameter">&#8594; void</span></span></dt>
<dd>Stop.</dd></dl></section>"#,
    );
    let s = snap(&[library(""), class]);
    let id = "package:demo_lib/demo_lib.dart#Api";
    assert!(
        get(&s, &format!("{id}.run"))
            .modifiers
            .contains(&"abstract".to_string())
    );
    assert!(
        !get(&s, &format!("{id}.stop"))
            .modifiers
            .contains(&"abstract".to_string())
    );
}

#[test]
fn a_method_whose_own_page_heading_says_abstract_is_abstract() {
    let class = page(
        API_DESC,
        r#"<h1><span class="kind-class">Api</span> class</h1>
<section class="summary offset-anchor" id="instance-methods"><dl class="callables">
<dt id="describe" class="callable"><span class="name"><a
href="../demo_lib/Api/describe.html">describe</a></span><span class="signature">() <span
class="returntype parameter">&#8594; String</span></span></dt>
<dd>Describe.</dd></dl></section>"#,
    );
    let member = page(
        "API docs for the describe method from the Api class, for the Dart programming language.",
        r#"<h1><span class="kind-method">describe</span> abstract method</h1>
<section class="summary source-code" id="source"><pre class="language-dart"><code
class="language-dart">String describe();</code></pre></section>"#,
    );
    let s = snap(&[library(""), class, member]);
    let id = "package:demo_lib/demo_lib.dart#Api";
    assert!(
        get(&s, &format!("{id}.describe"))
            .modifiers
            .contains(&"abstract".to_string())
    );
}

#[test]
fn html_const_constructor_carries_the_const_modifier() {
    let class = page(
        API_DESC,
        r#"<h1><span class="kind-class">Api</span> class</h1>
<section class="summary offset-anchor" id="constructors"><dl class="constructor-summary-list">
<dt id="Api.fixed" class="callable"><span class="name"><a
href="../demo_lib/Api/Api.fixed.html">Api.fixed</a></span><span class="signature">()</span></dt>
<dd><div class="constructor-modifier features">const</div></dd>
<dt id="Api.plain" class="callable"><span class="name"><a
href="../demo_lib/Api/Api.plain.html">Api.plain</a></span><span class="signature">()</span></dt>
<dd>Plain.</dd></dl></section>"#,
    );
    let s = snap(&[library(""), class]);
    let id = "package:demo_lib/demo_lib.dart#Api";
    assert!(
        get(&s, &format!("{id}.fixed"))
            .modifiers
            .contains(&"const".to_string())
    );
    assert!(
        !get(&s, &format!("{id}.plain"))
            .modifiers
            .contains(&"const".to_string())
    );
}
