//! Unit tests for `page`, kept beside the code they check.

use super::*;

/// A page of package `ex.com/m/p` with the given body.
fn page(body: &str) -> Package {
    let head = "<html><head><title>p package - ex.com/m/p - Go Packages</title></head>";
    Package::read(&format!("{head}<body>{body}</body></html>")).unwrap()
}

/// The import path comes from the header, else the title; the name from the title.
#[test]
fn the_identity_comes_from_the_header_or_the_title() {
    let p = page("");
    assert_eq!((p.path(), p.name()), ("ex.com/m/p", "p"));
    let header = "<div data-test-id=\"UnitHeader-importPath\">Import path: ex.com/internal/q</div>";
    let q = page(header);
    assert_eq!(q.path(), "ex.com/internal/q");
    assert!(q.internal());
    assert!(Package::read("<html><head><title>x</title></head></html>").is_err());
}

/// A heading's object takes the blocks after it, up to the first that is not one.
#[test]
fn a_heading_takes_the_blocks_after_it() {
    let p = page(
        "<h3 id=\"F\" data-kind=\"function\">func F</h3><div class=\"Documentation-declaration\">\
         <pre>func F()</pre></div><p>F does.</p><ul><li>x</li></ul><pre>var V int</pre>\
         <div>end</div><p>Not F.</p>",
    );
    let objects = p.objects();
    assert_eq!(objects.len(), 1);
    let f = &objects[0];
    assert_eq!(
        (f.id(), f.kind(), f.docs().as_str()),
        ("F", "function", "F does.")
    );
    assert_eq!(f.function().unwrap().name, "F");
    assert_eq!(f.values()[0].name, "V");
}

/// A value block takes the paragraphs after it, up to the next declaration.
#[test]
fn a_value_block_takes_its_paragraphs() {
    let p = page(
        "<section class=\"Documentation-constants\"><pre>const A = 1</pre><p>A.</p><div></div>\
         <p>Too.</p><pre>const B = 2</pre></section>",
    );
    let objects = p.objects();
    assert_eq!(objects[0].value_docs(), "A.\n\nToo.");
    assert_eq!(objects[1].values()[0].name, "B");
}

/// Links are kept under their text, and a package link and its member under the joined text.
#[test]
fn links_resolve_against_the_package() {
    let p = page(
        "<h3 id=\"F\" data-kind=\"function\">f</h3><pre>func F(<a href=\"/ex.com/dep\">dep</a>.\
         <a href=\"/ex.com/dep@v1.0.0#T\">T</a>, <a href=\"#Box\">Box</a>, \
         <a href=\"/builtin#int\">int</a>, <a href=\"#Box.M\">M</a>)</pre>",
    );
    let objects = p.objects();
    let links: Vec<(&str, &str)> = objects[0]
        .links()
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    assert_eq!(
        links,
        [
            ("Box", "ex.com/m/p.Box"),
            ("T", "ex.com/dep.T"),
            ("dep.T", "ex.com/dep.T"),
            ("int", "int")
        ]
    );
}

/// An object warns when it has no declaration, an unknown kind, or one that does not parse.
#[test]
fn unreadable_objects_warn() {
    let p = page(
        "<h3 id=\"A\" data-kind=\"function\">a</h3><p>none</p>\
         <h3 id=\"B\" data-kind=\"field\">b</h3><pre>x int</pre>\
         <h3 id=\"C\" data-kind=\"type\">c</h3><pre>var C = 1</pre>",
    );
    let warnings: Vec<String> = p.objects().iter().filter_map(Object::warning).collect();
    assert_eq!(
        warnings,
        [
            "A: no declaration block",
            "B: unknown data-kind `field`",
            "C: declaration not understood"
        ]
    );
}
