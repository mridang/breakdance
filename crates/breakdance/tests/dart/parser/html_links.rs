//! HTML links: bare links to this library and member page annotations.

use crate::common::*;
use breakdance::model::*;
use serde_json::json;

#[test]
fn html_bare_links_to_this_library_resolve_to_its_declarations() {
    let class = page(
        API_DESC,
        r#"<h1><span class="kind-class">Api</span> class</h1>
<section class="summary offset-anchor" id="instance-methods"><h2>Methods</h2><dl class="callables">
<dt id="level" class="callable"><span class="name">level</span><span class="signature">() <span
class="returntype parameter">&#8594; <a href="../demo_lib/Level.html">Level</a></span></span></dt>
<dd>Level.</dd></dl></section>"#,
    );
    let level = page(
        "API docs for the Level enum from the demo_lib library, for the Dart programming language.",
        r#"<h1><span class="kind-enum">Level</span> enum</h1>"#,
    );
    let s = snap(&[library(""), class, level]);
    let ret = ret_of(&s, "package:demo_lib/demo_lib.dart#Api.level");
    assert_eq!(ret.origin, Origin::Internal);
    assert_eq!(
        ret.target.as_deref(),
        Some("package:demo_lib/demo_lib.dart#Level")
    );
}

#[test]
fn html_member_pages_give_annotations_factory_and_visibility() {
    let lib = library(
        r#"<section class="summary offset-anchor" id="functions"><h2>Functions</h2><dl
        class="callables">
<dt id="helper" class="callable"><span class="name"><a
href="../demo_lib/helper.html">helper</a></span><span class="signature">() <span
class="returntype parameter">&#8594; String</span></span></dt>
<dd>Helper.</dd></dl></section>"#,
    );
    let class = page(
        API_DESC,
        r#"<h1><span class="kind-class">Api</span> class</h1>
<section class="summary offset-anchor" id="constructors"><dl class="constructor-summary-list">
<dt id="Api.empty" class="callable"><span class="name"><a
href="../demo_lib/Api/Api.empty.html">Api.empty</a></span><span
class="signature">()</span></dt><dd>Empty.</dd></dl></section>
<section class="summary offset-anchor" id="instance-methods"><h2>Methods</h2><dl class="callables">
<dt id="p" class="callable"><span class="name"><a href="../demo_lib/Api/p.html">p</a></span><span
class="signature">() <span class="returntype parameter">&#8594; void</span></span></dt>
<dd>P.</dd></dl></section>"#,
    );
    let helper = page(
        "API docs for the helper function from the demo_lib library, for the Dart programming \
        language.",
        r#"<h1><span class="kind-function">helper</span> function</h1>
<section class="summary source-code" id="source"><pre class="language-dart"><code
class="language-dart">@visibleForTesting String helper() =&gt; 'x';</code></pre></section>"#,
    );
    let p = page(
        "API docs for the p method from the Api class, for the Dart programming language.",
        r#"<h1><span class="kind-method">p</span> method</h1>
<section class="summary source-code" id="source"><pre class="language-dart"><code
class="language-dart">@protected void p() {}</code></pre></section>"#,
    );
    let empty = page(
        "API docs for the Api.empty constructor from Class Api from the demo_lib library, for the \
        Dart programming language.",
        r#"<h1><span class="kind-constructor">Api.empty</span> constructor</h1>
<section class="summary source-code" id="source"><pre class="language-dart"><code
class="language-dart">factory Api.empty() =&gt; Api();</code></pre></section>"#,
    );
    let s = snap(&[lib, class, helper, p, empty]);
    let id = "package:demo_lib/demo_lib.dart";
    let h = get(&s, &format!("{id}#helper"));
    assert!(h.internal);
    assert_eq!(h.annotations, ["visibleForTesting"]);
    assert_eq!(
        get(&s, &format!("{id}#Api.p")).visibility,
        Visibility::Protected
    );
    assert_eq!(
        get(&s, &format!("{id}#Api.empty")).ext["ctorKind"],
        json!("factory")
    );
}

#[test]
fn html_enum_values_are_located_at_the_enum_not_at_the_line_dartdoc_links() {
    let level = page(
        "API docs for the Level enum from the demo_lib library, for the Dart programming language.",
        r#"<a class="source-link" href="https://h/r/lib/demo.dart#L10">source</a>
<h1><span class="kind-enum">Level</span> enum</h1>
<section class="summary offset-anchor" id="constants"><h2>Constants</h2><dl class="properties">
<dt id="values" class="constant"><span class="name"><a
href="../demo_lib/Level/values-constant.html">values</a></span> <span class="signature">&#8594;
const List&lt;<a href="../demo_lib/Level.html">Level</a>&gt;</span></dt>
<dd>All values.</dd></dl></section>"#,
    );
    let values = page(
        "API docs for the values constant from the Level enum, for the Dart programming language.",
        r#"<a class="source-link" href="https://h/r/lib/demo.dart#L1">source</a>
<h1><span class="kind-constant">values</span> constant</h1>"#,
    );
    let s = snap(&[library(""), level, values]);
    let found = get(&s, "package:demo_lib/demo_lib.dart#Level.values");
    assert_eq!(found.location.as_ref().and_then(|l| l.line), Some(10));
}
