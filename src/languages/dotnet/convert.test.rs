//! Unit tests for `convert`, kept beside the code they check.

use super::*;

/// A type page of `uid` with a declaration and member blocks, each a uid and a declaration under
/// the section `section`.
fn page(uid: &str, title: &str, decl: &str, section: &str, members: &[(&str, &str)]) -> String {
    let blocks: String = members
        .iter()
        .map(|(uid, decl)| {
            format!(
                r#"<h4 data-uid="{uid}">m</h4><h5 class="declaration">Declaration</h5>
<div class="codewrapper"><pre>{decl}</pre></div>"#
            )
        })
        .collect();
    format!(
        r#"<article class="content" data-uid="{uid}"><h1>{title}</h1>
<h6>Assembly: Lib.dll</h6><h5 id="t_syntax">Syntax</h5>
<div class="codewrapper"><pre>{decl}</pre></div><h3 id="{section}">S</h3>{blocks}</article>"#
    )
}

/// The snapshot of the pages.
fn snapshot(pages: &[String]) -> Snapshot {
    let read: Vec<TypePage> = pages.iter().filter_map(|p| TypePage::read(p)).collect();
    let source = SourceInfo {
        tool: "t".into(),
        tool_version: None,
        format_version: None,
    };
    let note = Unresolved {
        symbol: None,
        reason: "n".into(),
    };
    Conversion::new(&read).snapshot(source, note)
}

/// The symbol with an id.
fn get<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
    s.symbols.iter().find(|x| x.id == id).unwrap()
}

#[test]
/// A member id carries the by-reference parameter ids and a conversion's target; a positional
/// reference with no type parameter table to name it stays as written.
fn member_ids() {
    let members = [
        (
            "Lib.Box`1.Map``1(``0@)",
            "public void Map&lt;U&gt;(ref U u)",
        ),
        (
            "Lib.Box`1.op_Implicit(`0)~Lib.Box{`0}",
            "public static implicit operator Box&lt;T&gt;(T v)",
        ),
    ];
    let box_page = page(
        "Lib.Box`1",
        "Class Box",
        "public class Box",
        "methods",
        &members,
    );
    let s = snapshot(&[box_page]);
    assert_eq!(s.package, "Lib");
    let map = get(&s, "Lib.Box`1#Map(ref ``0)");
    assert_eq!(
        map.signature.as_ref().unwrap().params[0].kind,
        ParamKind::ByRef
    );
    assert!(
        s.symbols
            .iter()
            .any(|x| x.id.starts_with("Lib.Box`1#op_Implicit(`0)->"))
    );
}

#[test]
/// A nested type is never wider than its parent, and a protected member of a sealed type is
/// internal.
fn effective_visibility() {
    let outer = page(
        "Lib.Outer",
        "Class Outer",
        "internal class Outer",
        "methods",
        &[],
    );
    let members = [("Lib.Outer.Inner.Run", "protected void Run()")];
    let decl = "public sealed class Outer.Inner";
    let inner = page("Lib.Outer.Inner", "Class Inner", decl, "methods", &members);
    let s = snapshot(&[outer, inner]);
    let nested = get(&s, "Lib.Outer.Inner");
    assert_eq!(nested.visibility, Visibility::Internal);
    assert_eq!(nested.parent.as_deref(), Some("Lib.Outer"));
    assert_eq!(nested.name, "Inner");
    assert_eq!(
        get(&s, "Lib.Outer.Inner#Run()").visibility,
        Visibility::Internal
    );
}

#[test]
/// A delegate carries its invoke's signature and has no members.
fn delegate_signature() {
    let decl = "public delegate int Handler(string name)";
    let s = snapshot(&[page(
        "Lib.Handler",
        "Delegate Handler",
        decl,
        "methods",
        &[],
    )]);
    let sig = get(&s, "Lib.Handler").signature.clone().unwrap();
    assert_eq!(sig.params[0].name, "name");
    assert_eq!(sig.returns.unwrap().text, "System.Int32");
}

#[test]
/// A member under a section the reader does not know is noted, and a repeated id is dropped
/// with a note.
fn notes_for_skipped_sections_and_duplicates() {
    let members = [("Lib.W.Run", "public void Run()")];
    let page = page(
        "Lib.W",
        "Class W",
        "public class W",
        "extensionMethods",
        &members,
    );
    let s = snapshot(&[page.clone(), page]);
    let reasons: Vec<&str> = s.unresolved.iter().map(|u| u.reason.as_str()).collect();
    assert!(reasons.contains(&"DocFX HTML section not read, member skipped"));
    assert!(reasons.contains(&"duplicate symbol id, later occurrence dropped"));
    assert_eq!(s.symbols.len(), 1);
}

#[test]
/// A type and its members take the places their "View Source" links give; a member without a
/// link, such as an enum case, takes its type's; a page without links places nothing.
fn locations_come_from_view_source_links() {
    let source = |line: u32| {
        format!(
            r#"<span class="small"><a href="https://github.com/o/r/blob/main/E.cs/#L{line}">
View Source</a></span>"#
        )
    };
    let html = format!(
        r#"<article class="content" data-uid="Lib.E"><h1>Enum E</h1>
<h6>Assembly: Lib.dll</h6><h5 id="t_syntax">Syntax</h5>
<div class="codewrapper"><pre>public enum E</pre></div>
<h3 id="fields">Fields</h3><table><tr><td>Red</td></tr></table>
<h3 id="methods">Methods</h3>{}<h4 data-uid="Lib.E.Go">m</h4>
<h5 class="declaration">Declaration</h5><div class="codewrapper"><pre>public void Go()</pre></div>
</article><div class="contribution">{}</div>"#,
        source(9),
        source(3)
    );
    let s = snapshot(&[html]);
    let line = |id: &str| {
        let location = get(&s, id).location.as_ref();
        location.map(|l| (l.file.clone(), l.line))
    };
    assert_eq!(line("Lib.E"), Some(("E.cs".into(), Some(3))));
    assert_eq!(line("Lib.E#Red"), Some(("E.cs".into(), Some(3))));
    assert_eq!(line("Lib.E#Go()"), Some(("E.cs".into(), Some(9))));
    let plain = page("Lib.Box", "Class Box", "public class Box", "fields", &[]);
    let symbols = snapshot(&[plain]).symbols;
    assert!(symbols.iter().all(|x| x.location.is_none()));
}
