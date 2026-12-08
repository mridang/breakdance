//! Unit tests for `model`, kept beside the code they check.

use super::*;

/// A source link gives its file name and line, on a local pkgsite, a forge or the Go browser.
#[test]
fn a_source_link_gives_the_file_and_the_line() {
    let links = [
        "/files/home/m/lib/example.com/lib/lib.go#L21",
        "https://github.com/o/r/blob/v1.0.0/sub/lib.go#L21",
        "https://cs.opensource.google/go/go/+/go1.22:src/net/lib.go;l=21",
        "https://bitbucket.org/o/r/src/v1/lib.go#lines-21",
    ];
    let read = links.map(|href| (Source(href).file(), Source(href).line()));
    assert_eq!(read, [(Some("lib.go"), Some(21)); 4]);
    assert_eq!(Source("https://ex.com/lib.go").line(), None);
    assert_eq!(Source("https://ex.com/readme#L2").file(), None);
}

/// A link pair resolves against the page's package, and a pair that names no symbol is dropped.
#[test]
fn link_pairs_resolve_against_the_page() {
    let pairs = [
        "Box #Box".to_string(),
        "Doc https://ex.com/readme".to_string(),
        "dep ".to_string(),
    ];
    let links = resolve("ex.com/m/p", &pairs);
    assert_eq!(links.get("Box").map(String::as_str), Some("ex.com/m/p.Box"));
    assert_eq!(links.len(), 1);
}
