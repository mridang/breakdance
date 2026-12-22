//! Unit tests for `page`, kept beside the code they check.

use super::*;

/// A gopages package page of `ex.com/m/p` with the given body, after its heading and file list.
fn page(body: &str) -> Package {
    let head = "<html><head><title>p - GoPages</title></head><body><h1>Package p</h1>\
                <div id=\"pkg-index\"><a href=\"/src/ex.com/m/p/a.go.html\">a.go</a></div>";
    read(&format!("{head}{body}</body></html>"))
        .unwrap()
        .unwrap()
}

/// The name comes from the heading, the import path from the directory of the file links, and the
/// overview from the paragraphs of the overview section.
#[test]
fn the_identity_comes_from_the_heading_and_the_file_links() {
    let p = page("<div id=\"pkg-overview\"><p>Doc.</p></div>");
    assert_eq!((p.path(), p.name(), p.doc()), ("ex.com/m/p", "p", "Doc."));
    assert!(!p.internal());
    let internal = read(
        "<html><head><title>q - GoPages</title></head><body><h1>Package q</h1>\
         <a href=\"/src/ex.com/m/internal/q/q.go.html#L1\">q.go</a></body></html>",
    );
    assert_eq!(internal.unwrap().unwrap().path(), "ex.com/m/internal/q");
}

/// A command's page is headed with its binary, and its package is `main`. A command that links its
/// files is read from them; one that links none names no import path, so it is skipped.
#[test]
fn a_command_page_is_the_main_package_or_skipped() {
    let title = "<html><head><title>traefik - GoPages</title></head><body>";
    let linked = format!(
        "{title}<h1>Command traefik</h1><a href=\"/src/ex.com/m/traefik.go.html\">main.go</a></body></html>"
    );
    let p = read(&linked).unwrap().unwrap();
    assert_eq!((p.name(), p.path()), ("main", "ex.com/m"));
    let bare = format!("{title}<h1>Command traefik</h1></body></html>");
    assert!(read(&bare).unwrap().is_none());
}

/// A directory listing, a source file, the package index and a 404 are not package pages, so they
/// are skipped; a package page with no file link has no import path and is an error.
#[test]
fn only_package_pages_are_read() {
    let title = "<html><head><title>x - GoPages</title></head><body>";
    for heading in [
        "Directory /src/ex.com",
        "Source file",
        "Packages",
        "Page not found",
    ] {
        let text = format!("{title}<h1>{heading}</h1></body></html>");
        assert!(read(&text).unwrap().is_none(), "{heading} is read");
    }
    let linkless = format!("{title}<h1>Package x</h1></body></html>");
    assert!(read(&linkless).is_err());
}

/// A function heading takes its declaration, its paragraphs and its source line.
#[test]
fn a_function_heading_takes_its_declaration_and_docs() {
    let p = page(
        "<h2 id=\"F\">func <a href=\"/src/ex.com/m/p/a.go.html#L3\">F</a> \
         <a class=\"permalink\" href=\"#F\">&#xb6;</a></h2>\
         <pre>func F(x <a href=\"#T\">T</a>) int</pre><p>F does.</p>",
    );
    let objects = p.objects();
    assert_eq!(objects.len(), 1);
    let f = &objects[0];
    assert_eq!((f.id(), f.kind(), f.docs()), ("F", "function", "F does."));
    assert_eq!(f.function().unwrap().name, "F");
    let at = f.location("ex.com/m").unwrap();
    assert_eq!((at.file.as_str(), at.line), ("p/a.go", Some(3)));
    assert_eq!(f.links().get("T").map(String::as_str), Some("ex.com/m/p.T"));
}

/// A method heading is named by its receiver's id and reads as a method of that type.
#[test]
fn a_method_heading_is_a_method_of_its_receiver() {
    let p = page(
        "<h2 id=\"T\">type T</h2><pre>type T struct{}</pre>\
         <h3 id=\"T.M\">func (T) <a href=\"/src/ex.com/m/p/a.go.html#L9\">M</a></h3>\
         <pre>func (_ T) M()</pre>",
    );
    let objects = p.objects();
    let m = &objects[1];
    assert_eq!((m.id(), m.kind(), m.owner()), ("T.M", "method", "T"));
    assert_eq!(m.function().unwrap().name, "M");
}

/// A declaration after a type's own declaration is a value of that type, as on pkgsite.
#[test]
fn declarations_after_a_type_are_its_values() {
    let p = page("<h2 id=\"T\">type T</h2><pre>type T int</pre><pre>var V T = 1</pre>");
    let values: Vec<String> = p.objects()[0]
        .values()
        .into_iter()
        .map(|v| v.name)
        .collect();
    assert_eq!(values, ["V"]);
}

/// Each declaration block of a constants section is one value, with the paragraphs after it.
#[test]
fn a_value_block_takes_its_paragraphs() {
    let p = page(
        "<h2 id=\"pkg-constants\">Constants</h2><p>Intro.</p>\
         <pre>const (\n<span id=\"A\">A</span> = 1\n)</pre><p>A is one.</p>\
         <pre>const B = 2</pre>",
    );
    let objects = p.objects();
    assert_eq!(objects.len(), 2);
    assert_eq!(objects[0].kind(), "value");
    assert_eq!(objects[0].value_docs(), "A is one.");
    assert_eq!(objects[0].values()[0].name, "A");
    assert_eq!(objects[1].values()[0].name, "B");
}

/// Links in the paragraphs and declarations resolve against the package.
#[test]
fn links_resolve_against_the_package() {
    let p = page(
        "<h2 id=\"F\">func F</h2><p>See <a href=\"#Box\">Box</a> and \
         <a href=\"https://pkg.go.dev/builtin/#any\">any</a>.</p>",
    );
    let links = p.objects()[0].links();
    assert_eq!(links.get("Box").map(String::as_str), Some("ex.com/m/p.Box"));
    assert_eq!(links.get("any").map(String::as_str), Some("any"));
}

/// Headings that name no function or type, such as a section or an example, start no object, so
/// the blocks after them belong to nothing.
#[test]
fn other_headings_start_no_object() {
    let p = page(
        "<h2 id=\"pkg-index\">Index</h2><pre>not a declaration</pre>\
         <h3 id=\"Example\">Example</h3><pre>func Example()</pre>",
    );
    assert!(p.objects().is_empty());
}

/// The files the page lists for the package are its source links with no line, without the test
/// files and without the links of other directories or of a declaration.
#[test]
fn the_files_are_the_listed_source_links_without_tests() {
    let page = |links: &str| {
        let head = "<html><head><title>p - GoPages</title></head><body><h1>Package p</h1>";
        let body = format!("{head}{links}</body></html>");
        read(&body).unwrap().unwrap()
    };
    let one = page(
        "<a href=\"/src/ex.com/m/p/a.go.html\">a.go</a>\
         <a href=\"/src/ex.com/m/p/a_test.go.html\">a_test.go</a>\
         <a href=\"/src/ex.com/m/p/a.go.html#L3\">F</a>\
         <a href=\"/src/ex.com/m/other/b.go.html\">b.go</a>",
    );
    let at = one.sole_file("ex.com/m").unwrap();
    assert_eq!((at.file.as_str(), at.line), ("p/a.go", None));
    let two = page(
        "<a href=\"/src/ex.com/m/p/a.go.html\">a.go</a>\
         <a href=\"/src/ex.com/m/p/b.go.html\">b.go</a>",
    );
    assert!(two.sole_file("ex.com/m").is_none());
    let none = page("<a href=\"/src/ex.com/m/p/a.go.html#L3\">F</a>");
    assert!(none.sole_file("ex.com/m").is_none());
}
