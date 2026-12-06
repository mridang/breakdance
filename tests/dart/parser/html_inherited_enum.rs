//! HTML inherited members, enum values, generic names and kinds from headings.

use crate::common::*;
use serde_json::json;
use breakdance::model::*;

#[test]
fn html_inherited_and_extension_members_are_not_declared_here() {
    let class = page(
        API_DESC,
        r#"<h1><span class="kind-class">Api</span> class</h1>
<section class="summary offset-anchor" id="instance-methods"><h2>Methods</h2><dl class="callables">
<dt id="toString" class="callable inherited"><span class="name">toString</span><span
class="signature">() <span class="returntype parameter">&#8594; String</span></span></dt>
<dd class="inherited">Inherited.</dd>
<dt id="name" class="property"><span class="name">name</span><span
class="signature">&#8594; String</span></dt>
<dd><p class="from-extension"><span
>Available on Enum, provided by the EnumName extension</span></p>The name.</dd>
<dt id="shout" class="callable"><span class="name">shout</span><span class="signature">() <span
class="returntype parameter">&#8594; String</span></span></dt>
<dd>Shouts.<div class="features"><span class="feature">inherited</span></div></dd></dl></section>"#,
    );
    let s = snap(&[library(""), class]);
    assert!(s.symbols.iter().all(|x| !x.id.ends_with("#Api.toString")));
    assert!(s.symbols.iter().all(|x| !x.id.ends_with("#Api.name")));
    let shout = get(&s, "package:demo_lib/demo_lib.dart#Api.shout");
    assert_eq!(shout.docs.as_deref(), Some("Shouts."));
}

#[test]
fn html_enum_values_generic_names_and_kinds_from_the_heading() {
    let lib = library(
        r#"<section class="summary offset-anchor" id="extensions"><dl>
<dt id="StringExt" class=""><span class="name">StringExt</span></dt><dd>Ext.</dd></dl></section>"#,
    );
    let level = page(
        "API docs for the Level enum from the demo_lib library, for the Dart programming language.",
        r#"<h1><span class="kind-enum">Level</span> enum</h1>
<section class="desc markdown"><p>Levels.</p></section>
<section class="summary offset-anchor" id="values"><h2>Values</h2><dl class="properties">
<dt id="low" class="constant"><span class="name">low</span> <span
class="signature">&#8594; const <a href="../demo_lib/Level.html">Level</a></span></dt>
<dd><p>Low.</p><div><span
class="signature"><code>const Level(1)</code></span></div></dd></dl></section>"#,
    );
    let repo = page(
        "API docs for the Repo class from the demo_lib library, for the Dart programming language.",
        concat!(
            r#"<h1><span class="kind-class">Repo&lt;<wbr><span "#,
            r#"class="type-parameter">T extends Comparable&lt;<wbr><span "#,
            r#"class="type-parameter">T</span>&gt;</span>, <span "#,
            r#"class="type-parameter">K</span>&gt;</span> class</h1>"#
        ),
    );
    let ext = page(
        "API docs for the StringExt extension from the demo_lib library, for the Dart programming \
        language.",
        r#"<h1><span class="kind-class">StringExt</span> extension</h1>"#,
    );
    let ext_type = page(
        "API docs for the UserId extension type from the demo_lib library, for the Dart \
        programming \
        language.",
        r#"<h1><span class="kind-class">UserId</span> extension type</h1>"#,
    );
    let s = snap(&[lib, level, repo, ext, ext_type]);
    let low = get(&s, "package:demo_lib/demo_lib.dart#Level.low");
    assert_eq!(low.kind, Kind::EnumCase);
    assert_eq!(low.docs.as_deref(), Some("Low."));
    let repo = get(&s, "package:demo_lib/demo_lib.dart#Repo");
    assert_eq!(repo.kind, Kind::Class);
    let names: Vec<_> = repo.type_params.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["T", "K"]);
    assert_eq!(repo.type_params[0].bounds[0].text, "Comparable<T>");
    assert_eq!(
        get(&s, "package:demo_lib/demo_lib.dart#StringExt").kind,
        Kind::Extension
    );
    let user = get(&s, "package:demo_lib/demo_lib.dart#UserId");
    assert_eq!(user.kind, Kind::Other);
    assert_eq!(user.ext["dartKind"], json!("extension_type"));
}
