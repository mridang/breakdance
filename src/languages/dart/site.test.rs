//! Unit tests for `site`, kept beside the code they check.

use super::*;

/// A dartdoc page of the `demo` package.
fn page(desc: &str, sidebar: &str, body: &str) -> String {
    format!(
        "<html><head><meta name=\"description\" content=\"{desc}\"></head><body>\
         <div class=\"package-name\">demo</div><ol><li class=\"self-crumb\">demo.dart</li></ol>\
         <div id=\"dartdoc-main-content\" data-below-sidebar=\"{sidebar}\">{body}</div>\
         </body></html>"
    )
}

/// The library page of `name`.
fn library(name: &str) -> String {
    page(
        &format!("API docs for the {name} library."),
        &format!("{name}/"),
        &format!("<h1><span class=\"kind-library\">{name}</span> library</h1>"),
    )
}

/// The prefixes of a package whose entry library is `demo`.
fn prefixes() -> BTreeMap<String, String> {
    BTreeMap::from([("demo".into(), "package:demo/demo.dart".into())])
}

#[test]
fn no_pages_is_an_error() {
    let error = Site::read(&[]).err().map(|e| e.to_string());
    assert_eq!(error.as_deref(), Some("no dart HTML pages given"));
}

#[test]
fn pages_without_a_library_page_are_an_error() {
    let class = page(
        "API docs for the Api class from the demo library.",
        "demo/Api-class-sidebar.html",
        "<h1><span class=\"kind-class\">Api</span> class</h1>",
    );
    let error = Site::read(&[&class]).err().map(|e| e.to_string());
    assert!(error.is_some_and(|e| e.starts_with("no dartdoc library page")));
}

#[test]
fn the_library_named_like_the_package_is_the_entry() {
    let site = Site::read(&[&library("other"), &library("demo")]).ok();
    let read = site.map(|s| (s.package().to_string(), s.prefix()));
    assert_eq!(read, Some(("demo".into(), "package:demo/demo.dart".into())));
}

#[test]
fn another_library_is_noted_as_skipped() {
    let site = Site::read(&[&library("demo"), &library("other")]).ok();
    let notes = site.map(|s| s.notes()).unwrap_or_default();
    let skipped = notes.iter().map(|n| n.reason.as_str());
    assert!(
        skipped
            .into_iter()
            .any(|r| r.contains("library other skipped"))
    );
}

#[test]
fn a_class_link_names_its_library() {
    assert_eq!(
        Site::link("../demo/Api-class.html", &prefixes()),
        Some(("Api".into(), "package:demo/demo.dart".into()))
    );
}

#[test]
fn an_sdk_link_names_a_dart_library() {
    let href = "https://api.dart.dev/stable/3.0.0/dart-core/num-class.html";
    assert_eq!(
        Site::link(href, &prefixes()),
        Some(("num".into(), "dart:core".into()))
    );
}

#[test]
fn a_link_to_another_package_names_its_library() {
    let href = "https://pub.dev/documentation/http/1.2.0/http/Client-class.html";
    assert_eq!(
        Site::link(href, &prefixes()),
        Some(("Client".into(), "package:http/http.dart".into()))
    );
}

#[test]
fn a_member_link_names_no_type() {
    assert_eq!(Site::link("../demo/Api/load.html", &prefixes()), None);
    assert_eq!(
        Site::link("../demo/Api/new-constructor.html", &prefixes()),
        None
    );
}

#[test]
fn a_declaration_link_names_its_directory() {
    assert_eq!(
        Site::declaration_link("../demo/Api-class.html#x", "demo"),
        Some(("demo".into(), "Api".into()))
    );
    assert_eq!(Site::declaration_link("Color.html", "demo"), None);
}

/// A page of `owner`'s member `name` whose source link points at `line` of `lib/demo.dart`.
fn member(owner: &str, name: &str, line: u32) -> String {
    page(
        &format!("API docs for the {name} method from Class {owner} from the demo library."),
        &format!("demo/{owner}-class-sidebar.html"),
        &format!(
            "<a class=\"source-link\" href=\"https://h/r/lib/demo.dart#L{line}\">source</a>\
             <h1><span class=\"kind-method\">{name}</span> method</h1>"
        ),
    )
}

/// A member is located by its page's source link, and an unnamed constructor by the page named
/// like its class.
#[test]
fn a_member_is_located_by_its_page() {
    let pages = [
        library("demo"),
        member("Api", "load", 7),
        member("Api", "Api", 3),
    ];
    let texts: Vec<&str> = pages.iter().map(String::as_str).collect();
    let site = Site::read(&texts).ok();
    let at = |name: &str| {
        let location = site.as_ref().and_then(|s| s.location("Api", name));
        location.map(|l| (l.file, l.line))
    };
    assert_eq!(at("load"), Some(("lib/demo.dart".into(), Some(7))));
    assert_eq!(at("new"), Some(("lib/demo.dart".into(), Some(3))));
    assert_eq!(at("save"), None);
}

/// A library page without a source link is located, derived, in the file its breadcrumb names.
#[test]
fn a_library_without_a_link_is_located_by_its_file() {
    let site = Site::read(&[&library("demo")]).ok();
    let located = site.map(|s| s.library_location());
    let located = located.map(|(l, derived)| (l.file, l.line, derived));
    assert_eq!(located, Some(("lib/demo.dart".into(), None, true)));
}
