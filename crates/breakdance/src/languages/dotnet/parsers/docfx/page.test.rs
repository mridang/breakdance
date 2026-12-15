//! Unit tests for `page`, kept beside the code they check.

use super::*;

/// A class page with a summary, an inheritance list, two sections and an enum-like case table.
const PAGE: &str = r#"<html><body><article class="content wrap" data-uid="Lib.Box`1">
<h1 data-uid="Lib.Box`1">Class Box&lt;T&gt;</h1>
<div class="markdown level0 summary"><p>A box.</p></div>
<div class="inheritance"><h5>Inheritance</h5>
<div><a class="xref" href="https://learn.microsoft.com/dotnet/api/system.object">object</a></div>
<div><span class="xref">Box&lt;T&gt;</span></div>
<div><a class="xref" href="Lib.Child.html">Child</a></div></div>
<div class="implements">
<div><a class="xref" href="Lib.IStore-2.html">IStore</a>&lt;T, int&gt;</div></div>
<h6><strong>Namespace</strong>: <a class="xref" href="Lib.html">Lib</a></h6>
<h6><strong>Assembly</strong>: Lib.dll</h6>
<h5 id="Lib_Box_1_syntax">Syntax</h5>
<div class="codewrapper"><pre><code>public class Box&lt;T&gt;</code></pre></div>
<h5 class="typeParameters">Type Parameters</h5>
<table><tr><td><span class="parametername">T</span></td></tr></table>
<h3 id="methods">Methods</h3>
<h4 data-uid="Lib.Box`1.Map``1(``0)">Map</h4>
<div class="markdown level1 summary"><p>Maps.</p></div>
<h5 class="declaration">Declaration</h5>
<div class="codewrapper"><pre><code> public U Map&lt;U&gt;(U u) </code></pre></div>
<h5 class="typeParameters">Type Parameters</h5>
<table><tr><td><span class="parametername">U</span></td></tr></table>
<h3 id="fields">Fields</h3>
<table><tr><th>Name</th></tr><tr><td>Red</td><td>x</td></tr><tr><td>Blue</td></tr></table>
<h3 id="extensionMethods">Extension Methods</h3>
<h4 data-uid="Lib.Ext.Shout(System.String)">Shout</h4>
</article></body></html>"#;

#[test]
/// The type's own values come from the article.
fn type_values() {
    let page = TypePage::read(PAGE).unwrap();
    assert_eq!(page.uid(), "Lib.Box`1");
    assert_eq!(page.kind(), "class");
    assert_eq!(page.namespace(), Some("Lib"));
    assert_eq!(page.assembly(), Some("Lib"));
    assert_eq!(page.decl(), "public class Box<T>");
    assert_eq!(page.tparams(), ["T"]);
    assert_eq!(page.docs(), Some("A box."));
}

#[test]
/// The bases stop at the page's own type, and names resolve through the page's links.
fn bases_and_interfaces() {
    let page = TypePage::read(PAGE).unwrap();
    assert_eq!(page.bases(), vec!["System.Object"]);
    assert_eq!(page.implements(), vec!["Lib.IStore`2{T,System.Int32}"]);
    assert_eq!(
        page.links().get("Box").map(String::as_str),
        Some("Lib.Box`1")
    );
    assert_eq!(
        page.links().get("IStore").map(String::as_str),
        Some("Lib.IStore`2")
    );
}

#[test]
/// Members take their section's kind; a case table gives one field per row; a section the
/// reader does not know gives no kind.
fn members_in_page_order() {
    let page = TypePage::read(PAGE).unwrap();
    let members = page.members();
    let summary: Vec<(Option<&str>, Option<&str>, &str)> =
        members.iter().map(|m| (m.kind, m.uid, m.decl)).collect();
    assert_eq!(
        summary,
        vec![
            (
                Some("method"),
                Some("Lib.Box`1.Map``1(``0)"),
                "public U Map<U>(U u)"
            ),
            (Some("field"), None, "Red"),
            (Some("field"), None, "Blue"),
            (None, Some("Lib.Ext.Shout(System.String)"), ""),
        ]
    );
    assert_eq!(members[0].tparams, ["U"]);
    assert_eq!(members[0].docs, Some("Maps."));
}

#[test]
/// A namespace page is no type page.
fn namespace_page_is_skipped() {
    let page = r#"<article class="content" data-uid="Lib"><h1>Namespace Lib</h1></article>"#;
    assert!(TypePage::read(page).is_none());
}

#[test]
/// A Learn link takes the namespace capitalized and the link text's case; a local link drops
/// its `.html` and writes its arity with a backtick.
fn link_targets() {
    let learn = "https://learn.microsoft.com/dotnet/api/system.collections.generic.list-1";
    assert_eq!(
        TypePage::target(learn, "List").as_deref(),
        Some("System.Collections.Generic.List`1")
    );
    assert_eq!(
        TypePage::target("Lib.Box-1.html#m", "Box").as_deref(),
        Some("Lib.Box`1")
    );
    assert_eq!(TypePage::target("https://example.com/x.html", "X"), None);
}

/// A page as the default template writes it for a GitHub repository: the type's "View Source"
/// link in the side bar, and each member's before its heading, past the overload anchor.
const SOURCED: &str = r#"<html><body><article class="content wrap" data-uid="Lib.Box">
<h1 data-uid="Lib.Box">Class Box</h1>
<h5 id="Lib_Box_syntax">Syntax</h5>
<div class="codewrapper"><pre><code>public class Box</code></pre></div>
<h3 id="methods">Methods</h3>
<span class="small pull-right mobile-hide"><span class="divider">|</span>
<a href="https://github.com/o/r/new/main/apiSpec/new?filename=Lib_Box_Open.md">Improve</a></span>
<span class="small pull-right mobile-hide">
<a href="https://github.com/o/r/blob/main/src/Lib/Box.cs/#L12">View Source</a></span>
<a id="Lib_Box_Open_" data-uid="Lib.Box.Open*"></a>
<h4 data-uid="Lib.Box.Open">Open()</h4>
<h5 class="declaration">Declaration</h5>
<div class="codewrapper"><pre><code>public void Open()</code></pre></div>
<h4 data-uid="Lib.Box.Shut">Shut()</h4>
</article>
<div class="sideaffix"><div class="contribution"><ul class="nav">
<li><a href="https://github.com/o/r/new/main/apiSpec/new?filename=Lib_Box.md">Improve</a></li>
<li><a href="https://github.com/o/r/blob/main/src/Lib/Box.cs/#L5">View Source</a></li>
</ul></div></div></body></html>"#;

#[test]
/// The side bar's link places the type and the link before a heading places its member; a
/// member without one, and a page without a side bar link, have no location.
fn view_source_links_give_locations() {
    let page = TypePage::read(SOURCED).unwrap();
    let at = |line| Location {
        linked: true,
        file: "src/Lib/Box.cs".into(),
        line: Some(line),
    };
    assert_eq!(page.location(), Some(at(5)));
    let members = page.members();
    assert_eq!(members[0].location(), Some(at(12)));
    assert_eq!(members[1].location(), None);
    assert_eq!(TypePage::read(PAGE).unwrap().location(), None);
}

#[test]
/// A source link names a file and a line only in the GitHub form.
fn source_links_name_a_file_and_line() {
    let place = TypePage::place("https://github.com/o/r/blob/v1/Box.cs#L7");
    let expected = Location {
        linked: true,
        file: "Box.cs".into(),
        line: Some(7),
    };
    assert_eq!(place, Some(expected));
    assert_eq!(TypePage::place("https://example.com/Box.cs"), None);
}
