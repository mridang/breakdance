//! The file of a constant or variable read from a gopages page. godoc links no source for a value
//! declaration, so its file is the one the package lists when it lists only one.

use super::gopages::{consts, func};
use crate::common::html_findings;

/// The gopages page of `ex.com/m/<dir>` that lists the given files, with the given body.
fn page(dir: &str, files: &[&str], body: &str) -> String {
    let links: String = files
        .iter()
        .map(|file| format!("<a href=\"/src/ex.com/m/{dir}/{file}.html\">{file}</a>"))
        .collect();
    format!(
        "<html><head><title>x - GoPages</title></head><body><h1>Package x</h1>{links}{body}</body></html>"
    )
}

/// The files of the findings of a constant removed from the package `p`, which lists `files`. A
/// second package keeps the module root above `p`.
fn files_of(files: &[&str]) -> Vec<Option<String>> {
    let other = page("q", &["q.go"], &func("Keep", "func Keep()"));
    let old = page("p", files, &consts("const Gone = 1"));
    let new = page("p", files, &consts("const Kept = 1"));
    let found = html_findings(&[&old, &other], &[&new, &other]);
    found.into_iter().map(|f| f.file).collect()
}

#[test]
fn a_constant_is_in_the_only_file_the_package_lists() {
    assert_eq!(files_of(&["a.go"]), [Some("p/a.go".to_string())]);
}

#[test]
fn a_test_file_is_not_a_file_of_the_package() {
    assert_eq!(
        files_of(&["a.go", "a_test.go"]),
        [Some("p/a.go".to_string())]
    );
}

#[test]
fn a_constant_of_a_package_with_several_files_has_no_file() {
    assert_eq!(files_of(&["a.go", "b.go"]), [None]);
}
