//! Unit tests for `parser`, kept beside the code they check.

use super::*;

/// A gopages package page of `ex.com/m/x` with no objects.
const PACKAGE: &str = "<html><head><title>x - GoPages</title></head><body><h1>Package x</h1>\
    <a href=\"/src/ex.com/m/x/x.go.html\">x.go</a></body></html>";

/// A page names gopages by its `- GoPages` title and pkgsite by its `- Go Packages` title, and a
/// page with any other title names neither.
#[test]
fn a_page_is_read_as_the_generator_its_title_names() {
    assert_eq!(Generator::of(PACKAGE), Some(Generator::Gopages));
    let pkgsite = "<html><head><title>x package - ex.com/m/x - Go Packages</title></head></html>";
    assert_eq!(Generator::of(pkgsite), Some(Generator::Pkgsite));
    let godoc = "<html><head><title>{{html .}} - Go Documentation Server</title></head></html>";
    assert_eq!(Generator::of(godoc), None);
    assert_eq!(Generator::of("{{with .PDoc}}<script></script>"), None);
}

/// A template fragment, a page of another tool, and a gopages page that is not a package are all
/// skipped, so only the package page is read.
#[test]
fn fragments_and_non_package_pages_are_skipped() {
    let fragment = "{{with .PDoc}}<script>{{$.AnalysisData}}</script>";
    let directory = "<html><head><title>/src - GoPages</title></head><body>\
        <h1>Directory /src</h1></body></html>";
    assert!(adapt_html(&[fragment, directory]).is_err());
    assert!(adapt_html(&[fragment, directory, PACKAGE]).is_ok());
}
