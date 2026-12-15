//! HTML property kinds, which follow the member page.

use crate::common::*;
use breakdance::model::*;

#[test]
fn html_property_kinds_follow_the_member_page() {
    let api = page(
        API_DESC,
        r#"<h1><span class="kind-class">Api</span> class</h1>
<section class="summary offset-anchor" id="instance-properties"><dl class="properties">
<dt id="count" class="property"><span class="name"><a
href="../demo_lib/Api/count.html">count</a></span> <span
class="signature">&#8594; int</span></dt><dd>Count.<div class="features"><span
class="feature">no setter</span></div></dd>
<dt id="name" class="property"><span class="name"><a
href="../demo_lib/Api/name.html">name</a></span> <span
class="signature">&#8596; String</span></dt><dd>Name.<div class="features"><span
class="feature">getter/setter pair</span></div></dd>
<dt id="level" class="property"><span class="name"><a
href="../demo_lib/Api/level.html">level</a></span> <span
class="signature">&#8596; int</span></dt><dd>Level.<div class="features"><span
class="feature">getter/setter pair</span></div></dd>
<dt id="sink" class="property"><span class="name"><a
href="../demo_lib/Api/sink.html">sink</a></span> <span
class="signature">&#8592; void Function(int)</span></dt><dd>Sink.<div class="features"><span
class="feature">no getter</span></div></dd>
<dt id="limit" class="property"><span class="name"><a
href="../demo_lib/Api/limit.html">limit</a></span> <span
class="signature">&#8594; int</span></dt><dd>Limit.<div class="features"><span
class="feature">final</span></div></dd>
<dt id="ceiling" class="property"><span class="name"><a
href="../demo_lib/Api/ceiling.html">ceiling</a></span> <span
class="signature">&#8594; int</span></dt><dd>Ceiling.</dd>
</dl></section>"#,
    );
    let member = |name: &str, code: &str| {
        page(
            &format!(
                "API docs for the {name} property from Class Api from the demo_lib library, for \
                the \
                Dart programming language."
            ),
            &format!(
                r#"<h1><span class="kind-property">{name}</span> property</h1>
<section class="summary source-code" id="source"><pre class="language-dart"><code
class="language-dart">{code}</code></pre></section>"#
            ),
        )
    };
    let s = snap(&[
        library(""),
        api,
        member("count", "int get count =&gt; 1;"),
        member("name", "String name;"),
        member("level", "int get level =&gt; 0;"),
        member("sink", "set sink(void Function(int) handler);"),
        member("limit", "final int limit;"),
        member("ceiling", "static const int ceiling = 3;"),
    ]);
    let id = "package:demo_lib/demo_lib.dart#Api";
    assert_eq!(get(&s, &format!("{id}.count")).kind, Kind::Property);
    assert!(
        get(&s, &format!("{id}.count"))
            .modifiers
            .contains(&"get".to_string())
    );
    assert_eq!(get(&s, &format!("{id}.name")).kind, Kind::Field);
    assert!(
        get(&s, &format!("{id}.level"))
            .modifiers
            .contains(&"get".to_string())
    );
    let set = get(&s, &format!("{id}.level="));
    assert!(set.modifiers.contains(&"set".to_string()));
    assert_eq!(set.ty.as_ref().unwrap().text, "int");
    let sink = get(&s, &format!("{id}.sink="));
    assert!(sink.modifiers.contains(&"set".to_string()));
    let p = &sink.signature.as_ref().unwrap().params[0];
    assert_eq!(
        (p.name.as_str(), p.kind),
        ("handler", ParamKind::Positional)
    );
    assert_eq!(get(&s, &format!("{id}.limit")).kind, Kind::Field);
    assert!(
        get(&s, &format!("{id}.limit"))
            .modifiers
            .contains(&"final".to_string())
    );
    assert_eq!(get(&s, &format!("{id}.ceiling")).kind, Kind::Field);
}

#[test]
fn a_constant_takes_its_value_from_the_source_its_page_shows() {
    let api = page(
        API_DESC,
        r#"<h1><span class="kind-class">Api</span> class</h1>
<section class="summary offset-anchor" id="constants"><dl class="properties">
<dt id="name" class="constant"><span class="name"><a
href="../demo_lib/Api/name-constant.html">name</a></span> <span
class="signature">&#8594; const String</span></dt><dd>Name.</dd>
</dl></section>"#,
    );
    let member = page(
        "API docs for the name constant from the Api class, for the Dart programming language.",
        r#"<h1><span class="kind-property">name</span> constant</h1>
<section class="summary source-code" id="source"><pre class="language-dart"><code
class="language-dart">static const String name = &#39;dart&#39;;</code></pre></section>"#,
    );
    let s = snap(&[library(""), api, member]);
    let name = get(&s, "package:demo_lib/demo_lib.dart#Api.name");
    assert_eq!(name.value.as_deref(), Some("'dart'"));
}
