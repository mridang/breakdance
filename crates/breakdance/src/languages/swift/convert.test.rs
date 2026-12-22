//! Unit tests for `convert`, kept beside the private code they check.

use super::super::parsers::{docc_archive, docc_html};
use super::*;

/// A page of kind `eyebrow` titled `title` under `ancestors`, at `url`, with `extra` in its body.
fn page(url: &str, eyebrow: &str, ancestors: &[&str], title: &str, extra: &str) -> DocPage {
    let crumbs: String = ancestors
        .iter()
        .map(|a| format!("<div class='hierarchy-item'><a class='parent'>{a}</a></div>"))
        .collect();
    docc_html::page::read(&format!(
        "<html><head><meta property='og:url' content='https://x/documentation/{url}'></head>\
        <body>{crumbs}<div class='topictitle'><span class='eyebrow'>{eyebrow}</span>\
        <h1 class='title'>{title}</h1></div>{extra}</body></html>"
    ))
    .expect("a page")
}

/// A `Conforms To` section with one entry, linked to `href` when it is not empty.
fn conforms(href: &str, text: &str) -> String {
    let entry = match href {
        "" => text.to_string(),
        _ => format!("<a href='{href}'>{text}</a>"),
    };
    format!(
        "<section class='contenttable-section'><h3 class='contenttable-title'>Conforms To</h3>\
        <ul><li class='relationships-item'>{entry}</li></ul></section>"
    )
}

#[test]
/// Supertypes come out sorted by relation and text, linked ones internal and `Swift.` builtin.
fn supertypes_sort_and_resolve_their_links() {
    let pages = [
        page(
            "m/s",
            "Structure",
            &["M"],
            "S",
            &[
                conforms("", "Swift.Sendable"),
                conforms("/documentation/m/p", "P"),
                conforms("", "Swift.Sendable"),
                conforms("", "Other.Q"),
            ]
            .concat(),
        ),
        page("m/p", "Protocol", &["M"], "P", ""),
    ];
    let conversion = Conversion::new(&pages, Generator::DoccHtml);
    let got: Vec<(String, Origin, Option<String>)> = conversion
        .supertypes(&pages[0])
        .into_iter()
        .map(|s| (s.ty.text, s.ty.origin, s.ty.target))
        .collect();
    assert_eq!(
        got,
        [
            ("Other.Q".into(), Origin::External, None),
            ("P".into(), Origin::Internal, Some("M.P".into())),
            ("Swift.Sendable".into(), Origin::Builtin, None),
        ]
    );
}

#[test]
/// A member takes its parent page, and a requirement badge counts only under a parent.
fn members_take_their_parent_and_requirement() {
    let badge = "<div class='requirement-metadata'><strong>Optional</strong></div>";
    let pages = [
        page("m/p", "Protocol", &["M"], "P", ""),
        page("m/p/f()", "Instance Method", &["M", "P"], "f()", badge),
        page("m/q/g()", "Instance Method", &["M", "Q"], "g()", badge),
    ];
    let snapshot = Conversion::new(&pages, Generator::DoccHtml).snapshot(&[]);
    let f = &snapshot.symbols[1];
    assert_eq!(f.parent.as_deref(), Some("M.P"));
    assert_eq!(f.modifiers, ["optional"]);
    assert_eq!(f.ext["protocol_requirement"], json!("optional"));
    let g = &snapshot.symbols[2];
    assert_eq!(g.parent, None);
    assert_eq!(g.ext["container"], json!("M.Q"));
    assert!(!g.ext.contains_key("protocol_requirement"));
}

#[test]
/// The first page of a key wins, and the first symbol carries the graph headers and the gaps.
fn the_first_page_of_a_key_wins() {
    let pages = [
        page("m", "Framework", &[], "M", ""),
        page("m/s", "Structure", &["M"], "S", ""),
        page("m/s2", "Class", &["M"], "S", ""),
    ];
    let snapshot = Conversion::new(&pages, Generator::DoccHtml).snapshot(&["gap"]);
    assert_eq!(snapshot.package, "M");
    assert_eq!(snapshot.symbols.len(), 1);
    assert_eq!(snapshot.symbols[0].kind, Kind::Struct);
    assert_eq!(snapshot.symbols[0].ext["html_gaps"], json!(["gap"]));
    assert_eq!(
        snapshot.symbols[0].ext["swift_graphs"][0]["module"]["name"],
        "M"
    );
}

#[test]
/// A function outside any type is a function, inside one a method, and `let` a constant.
fn kinds_follow_nesting_and_the_introducer() {
    let pages = [
        page("m/f()", "Function", &["M"], "f()", ""),
        page("m/t/g()", "Function", &["M", "T"], "g()", ""),
    ];
    assert_eq!(Conversion::kind(&pages[0], None), Kind::Function);
    assert_eq!(Conversion::kind(&pages[1], None), Kind::Method);
    let constant = page("m/c", "Global Constant", &["M"], "c", "");
    assert_eq!(Conversion::kind(&constant, Some("let")), Kind::Constant);
}

#[test]
/// A symbol is located by its own source link; a member without one takes its container's file
/// with no line, and a symbol with neither has no location.
fn a_member_without_a_source_link_takes_its_containers_file() {
    let link = "<a class='declaration-source-link' \
                href='https://h/o/r/blob/main/Sources/M/S.swift#L4'>S.swift</a>";
    let member = "<a class='declaration-source-link' \
                  href='https://h/o/r/blob/main/Sources/M/S.swift#L9'>S.swift</a>";
    let pages = [
        page("m/s", "Structure", &["M"], "S", link),
        page("m/s/a", "Instance Property", &["M", "S"], "a", member),
        page("m/s/b", "Instance Property", &["M", "S"], "b", ""),
        page("m/t", "Structure", &["M"], "T", ""),
        page("m/t/c", "Instance Property", &["M", "T"], "c", ""),
    ];
    let conversion = Conversion::new(&pages, Generator::DoccHtml);
    let at = |i: usize| conversion.location(&pages[i]).map(|l| (l.file, l.line));
    let file = |line| Some(("Sources/M/S.swift".to_string(), line));
    assert_eq!(at(0), file(Some(4)));
    assert_eq!(at(1), file(Some(9)));
    assert_eq!(at(2), file(None));
    assert_eq!((at(3), at(4)), (None, None));
}

#[test]
/// A callable whose declaration writes `@discardableResult` records it as a flag; others do not.
fn discardable_result_is_recorded_as_a_flag() {
    let decl = "<section class='declaration'><pre class='source'><code>\
        <span class='token-attribute'>@discardableResult</span> \
        <span class='token-keyword'>func</span> <span class='token-identifier'>f</span>()\
        </code></pre></section>";
    let pages = [
        page("m/f()", "Function", &["M"], "f()", decl),
        page("m/g()", "Function", &["M"], "g()", ""),
    ];
    let snapshot = Conversion::new(&pages, Generator::DoccHtml).snapshot(&[]);
    assert_eq!(snapshot.symbols[0].ext["discardable_result"], json!(true));
    assert!(!snapshot.symbols[1].ext.contains_key("discardable_result"));
}

/// A method document `fast()` whose url ends with `suffix`, linked to a source line when `line`
/// is given.
fn method_doc(suffix: &str, line: Option<u32>) -> DocPage {
    let source = line.map_or(String::new(), |n| {
        format!(
            r#","remoteSource": {{"url": "https://github.com/o/r/blob/abc/Sources/Lib/Mode.swift#L{n}"}}"#
        )
    });
    let text = format!(
        r#"{{"identifier": {{"url": "doc://Lib/documentation/Lib/Mode/fast(){suffix}", "interfaceLanguage": "swift"}},
        "metadata": {{"title": "fast()", "roleHeading": "Instance Method", "role": "symbol",
        "symbolKind": "method"{source}}},
        "hierarchy": {{"paths": [["doc://Lib/documentation/Lib", "doc://Lib/documentation/Lib/Mode"]]}},
        "references": {{}}, "primaryContentSections": []}}"#
    );
    docc_archive::page::read(&text).expect("a page")
}

#[test]
/// Overloads that share one id keep the one whose page names a source line, whichever sorts last.
fn an_unlocated_twin_does_not_hide_the_line_of_an_overload() {
    for pages in [
        [method_doc("-a1", Some(103)), method_doc("", None)],
        [method_doc("", None), method_doc("-a1", Some(103))],
    ] {
        let conversion = Conversion::new(&pages, Generator::DoccArchive);
        let snapshot = conversion.snapshot(&[]);
        let found: Vec<_> = snapshot
            .symbols
            .iter()
            .filter(|s| s.id.ends_with("fast()"))
            .collect();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].location.as_ref().and_then(|l| l.line), Some(103));
    }
}

#[test]
/// A page whose external id names a synthesized symbol is recorded as inherited.
fn a_synthesized_page_is_recorded_as_inherited() {
    let page = |external_id: &str| {
        let text = format!(
            r#"{{"identifier": {{"url": "doc://Lib/documentation/Lib/Mode/_=(_:_:)", "interfaceLanguage": "swift"}},
            "metadata": {{"title": ">=(_:_:)", "roleHeading": "Operator", "role": "symbol",
            "symbolKind": "op", "externalID": "{external_id}"}},
            "hierarchy": {{"paths": [["doc://Lib/documentation/Lib", "doc://Lib/documentation/Lib/Mode"]]}},
            "references": {{}}, "primaryContentSections": []}}"#
        );
        docc_archive::page::read(&text).expect("a page")
    };
    let inherited = [page("s:SLsE2geoiySbx_xtFZ::SYNTHESIZED::s:3Lib4ModeV")];
    let declared = [page("s:3Lib4ModeV2geoiySbAC_SStFZ")];
    let flag = |pages: &[DocPage]| {
        let symbols = Conversion::new(pages, Generator::DoccArchive)
            .snapshot(&[])
            .symbols;
        symbols[0].ext.get("synthesized").cloned()
    };
    assert_eq!(flag(&inherited), Some(json!(true)));
    assert_eq!(flag(&declared), None);
}

#[test]
/// A required member that a second page documents under the same name has a default
/// implementation, and one that only one page documents does not.
fn a_requirement_documented_twice_is_defaulted() {
    let required = "<div class='requirement-metadata'><strong>Required</strong></div>";
    let pages = [
        page("m/p", "Protocol", &["M"], "P", ""),
        page("m/p/f()", "Instance Method", &["M", "P"], "f()", required),
        page("m/p/f()-4sa1l", "Instance Method", &["M", "P"], "f()", ""),
        page("m/p/g()", "Instance Method", &["M", "P"], "g()", required),
    ];
    let conversion = Conversion::new(&pages, Generator::DoccHtml);
    let defaulted: Vec<&str> = conversion.defaulted.iter().map(String::as_str).collect();
    assert_eq!(defaulted, [pages[1].key()]);
}

/// A function page `over(_:)` in `Lib` whose parameter has the type `ty`, under the URL `url`.
fn over(url: &str, ty: &str) -> DocPage {
    let declaration = format!(
        "<section class='declaration'><pre class='source'><code>\
        <span class='token-keyword'>func</span> <span class='token-identifier'>over</span>(\
        <span class='token-externalParam'>_</span> <span class='token-internalParam'>a</span>: \
        <span class='type-identifier-link'><span>{ty}</span></span>)</code></pre></section>"
    );
    page(url, "Function", &["Lib"], "over(_:)", &declaration)
}

#[test]
/// Overloads that write different parameter types are one symbol each, named by those types, and
/// a function that is not overloaded keeps its plain name.
fn overloads_are_told_apart_by_their_parameter_types() {
    let pages = [
        over("lib/over(_:)-1aaaa", "Int"),
        over("lib/over(_:)-2bbbb", "String"),
    ];
    let snapshot = Conversion::new(&pages, Generator::DoccHtml).snapshot(&[]);
    let ids: Vec<&str> = snapshot.symbols.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["Lib.over(_:)#Int", "Lib.over(_:)#String"]);
    let single = [over("lib/over(_:)", "Int")];
    let snapshot = Conversion::new(&single, Generator::DoccHtml).snapshot(&[]);
    assert_eq!(snapshot.symbols[0].id, "Lib.over(_:)");
}

#[test]
/// Two pages that write the same parameter types are one overload, not two symbols.
fn pages_with_the_same_parameter_types_stay_one_symbol() {
    let pages = [
        over("lib/over(_:)-1aaaa", "Int"),
        over("lib/over(_:)-2bbbb", "Int"),
    ];
    let snapshot = Conversion::new(&pages, Generator::DoccHtml).snapshot(&[]);
    assert_eq!(snapshot.symbols.len(), 1);
    assert_eq!(snapshot.symbols[0].id, "Lib.over(_:)");
}
