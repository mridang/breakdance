//! HTML parameters: named, optional and typedef names, and single-library directives.

use crate::common::*;
use breakdance::model::*;

#[test]
fn html_named_and_optional_parameters_and_typedef_names() {
    let lib = library(
        r#"<section class="summary" id="typedefs"><dl>
<dt id="Callback" class="callable"><span class="name"><a
href="Callback.html">Callback</a></span><span class="signature"><span
class="returntype parameter">= void Function<span class="signature">(<span class="parameter"
id="param-message"><span class="type-annotation"><a
href="https://api.dart.dev/stable/3.13.0/dart-core/String-class.html">String</a></span> <span
class="parameter-name">message</span></span>)</span></span></span></dt>
<dd>Callback type.</dd></dl></section>"#,
    );
    let class = page(
        API_DESC,
        r#"<h1><span class="kind-class">Api</span> class</h1>
<section class="summary offset-anchor" id="instance-methods"><h2>Methods</h2><dl class="callables">
<dt id="find" class="callable"><span class="name"><a
href="../demo_lib/Api/find.html">find</a></span><span class="signature">(<wbr><span
class="parameter" id="find-param-key"><span class="type-annotation">String</span> <span
class="parameter-name">key</span>, {</span><span class="parameter"
id="find-param-limit"><span>required</span> <span class="type-annotation"><a
href="https://api.dart.dev/stable/3.13.0/dart-core/int-class.html">int</a></span> <span
class="parameter-name">limit</span>, </span><span class="parameter" id="find-param-offset"><span
class="type-annotation"><a
href="https://api.dart.dev/stable/3.13.0/dart-core/int-class.html">int</a></span> <span
class="parameter-name">offset</span> = <span class="default-value">0</span></span>}) <span
class="returntype parameter">&#8594; String?</span></span></dt>
<dd>Find one.</dd>
<dt id="pick" class="callable"><span class="name"><a
href="../demo_lib/Api/pick.html">pick</a></span><span class="signature">([<span class="parameter"
id="pick-param-x"><span class="type-annotation">int</span> <span
class="parameter-name">x</span></span>]) <span
class="returntype parameter">&#8594; void</span></span></dt>
<dd>Pick.</dd>
</dl></section>"#,
    );
    let s = snap(&[lib, class]);
    let find = get(&s, "package:demo_lib/demo_lib.dart#Api.find");
    let params = &find.signature.as_ref().unwrap().params;
    let shape: Vec<_> = params
        .iter()
        .map(|p| (p.name.as_str(), p.kind, p.optional, p.default.as_deref()))
        .collect();
    assert_eq!(
        shape,
        vec![
            ("key", ParamKind::Positional, false, None),
            ("limit", ParamKind::KeywordOnly, false, None),
            ("offset", ParamKind::KeywordOnly, true, Some("0")),
        ]
    );
    let pick = get(&s, "package:demo_lib/demo_lib.dart#Api.pick");
    let p = &pick.signature.as_ref().unwrap().params[0];
    assert_eq!((p.kind, p.optional), (ParamKind::Positional, true));
    assert!(s.unresolved.iter().all(|u| !u.reason.contains("`message`")));
}

#[test]
fn html_single_library_keeps_declarations_named_by_another_directive() {
    let class = page(
        "API docs for the Api class from the renamed_lib library, for the Dart programming \
        language.",
        r#"<h1><span class="kind-class">Api</span> class</h1>
<section class="summary offset-anchor" id="instance-methods"><dl class="callables">
<dt id="run" class="callable"><span class="name"><a
href="../demo_lib/Api/run.html">run</a></span><span class="signature">() <span
class="returntype parameter">&#8594; void</span></span></dt>
<dd>Run.</dd></dl></section>"#,
    );
    let s = snap(&[library(""), class]);
    assert!(
        s.symbols
            .iter()
            .any(|x| x.id == "package:demo_lib/demo_lib.dart#Api.run")
    );
}

#[test]
fn html_renamed_single_library_keeps_nullable_parameter_types() {
    let class = page(
        "API docs for the Api class from the renamed_lib library, for the Dart programming \
        language.",
        r#"<h1><span class="kind-class">Api</span> class</h1>
<section class="summary offset-anchor" id="instance-methods"><dl class="callables">
<dt id="set" class="callable"><span class="name"><a
href="../demo_lib/Api/set.html">set</a></span><span class="signature">(<span class="parameter"
id="set-param-value"><span class="type-annotation"><a
href="https://api.dart.dev/stable/3.13.0/dart-core/String-class.html">String</a>?</span> <span
class="parameter-name">value</span></span>) <span
class="returntype parameter">&#8594; void</span></span></dt>
<dd>Set.</dd></dl></section>"#,
    );
    let s = snap(&[library(""), class]);
    let set = get(&s, "package:demo_lib/demo_lib.dart#Api.set");
    let ty = set.signature.as_ref().unwrap().params[0]
        .ty
        .as_ref()
        .unwrap();
    assert_eq!((ty.text.as_str(), ty.nullable), ("String?", Some(true)));
}
