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
