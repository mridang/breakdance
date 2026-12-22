//! HTML members, parameters and origins of a class page.

use crate::common::*;
use breakdance::languages::dart::parser::adapt_html;
use breakdance::model::*;

const MEMBERS_PAGE: &str = include_str!("../../fixtures/dart/samples/html-members/page.html");

const MEMBERS_LIB: &str = include_str!("../../fixtures/dart/samples/html-members/lib.html");

#[test]
fn html_members_parameters_and_origins() {
    let s = adapt_html(&[MEMBERS_LIB, MEMBERS_PAGE]).unwrap();
    let id = "package:lib/lib.dart";
    let b = get(&s, &format!("{id}#Box"));
    assert_eq!(b.modifiers, ["sealed"]);
    assert_eq!(b.type_params[0].name, "T");
    assert_eq!(b.type_params[0].bounds[0].text, "Item");
    let ctor = get(&s, &format!("{id}#Box.named"));
    assert!(ctor.modifiers.contains(&"factory".to_string()));
    let ps = &ctor.signature.as_ref().unwrap().params;
    assert_eq!(ps[0].kind, ParamKind::Positional);
    assert!(!ps[0].optional);
    assert!(ps[1].optional && ps[1].default.as_deref() == Some("2"));
    let send = get(&s, &format!("{id}#Box.send"));
    assert_eq!(
        send.deprecated,
        Some(Deprecation {
            message: None,
            since: None,
            for_removal: false
        })
    );
    let ps = &send.signature.as_ref().unwrap().params;
    let h = ps[0].ty.as_ref().unwrap();
    assert_eq!(
        (h.origin, h.target.as_deref()),
        (Origin::External, Some("package:http/http.dart#Headers"))
    );
    assert_eq!(
        (ps[1].name.as_str(), ps[1].kind, ps[1].optional),
        ("item", ParamKind::KeywordOnly, false)
    );
    assert_eq!(ps[1].ty.as_ref().unwrap().origin, Origin::TypeParam);
    assert_eq!(
        (
            ps[2].name.as_str(),
            ps[2].optional,
            ps[2].default.as_deref()
        ),
        ("loud", true, Some("false"))
    );
    assert!(
        get(&s, &format!("{id}#Box.make"))
            .modifiers
            .contains(&"static".to_string())
    );
    assert_eq!(get(&s, &format!("{id}#Box.size")).kind, Kind::Field);
    assert!(
        get(&s, &format!("{id}#Box.size"))
            .modifiers
            .contains(&"final".to_string())
    );
    let label = get(&s, &format!("{id}#Box.label"));
    assert_eq!(label.kind, Kind::Property);
    assert_eq!(label.ty.as_ref().unwrap().nullable, Some(true));
    assert!(s.symbols.iter().all(|x| x.name != "hashCode"));
    let run = get(&s, &format!("{id}#run"));
    assert_eq!(run.kind, Kind::Function);
    assert_eq!(get(&s, &format!("{id}#max")).kind, Kind::Constant);
}

#[test]
fn html_extension_members_are_read_though_they_say_they_are_provided_by_the_extension() {
    let extension = page(
        "API docs for the Tools extension from the demo_lib library, for the Dart programming language.",
        r#"<h1><span class="kind-class">Tools</span> extension</h1>
<section class="summary offset-anchor" id="instance-methods"><h2>Methods</h2><dl class="callables">
<dt id="shout" class="callable"><span class="name"><a
href="../demo_lib/Tools/shout.html">shout</a></span><span class="signature">()
<span class="returntype parameter">&#8594; String</span></span></dt>
<dd><p class="from-extension"><span>Available on String, provided by the
<a href="../demo_lib/Tools.html">Tools</a> extension</span></p></dd></dl></section>"#,
    );
    let s = snap(&[library(""), extension]);
    let shout = get(&s, "package:demo_lib/demo_lib.dart#Tools.shout");
    assert_eq!(shout.kind, Kind::Method);
}
