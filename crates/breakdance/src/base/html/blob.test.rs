//! Unit tests for `blob`, kept beside the code they check.

use super::*;

fn at(href: &str) -> Option<(String, Option<u32>)> {
    blob_location(href).map(|l| (l.file, l.line))
}

fn file(path: &str, line: Option<u32>) -> Option<(String, Option<u32>)> {
    Some((path.to_string(), line))
}

#[test]
fn a_blob_link_gives_the_path_from_the_repository_root() {
    let links = [
        "https://github.com/o/r/blob/0a1b2c3/packages/x/src/a.ts#L12",
        "https://github.com/o/r/blob/main/packages/x/src/a.ts/#L12",
        "https://gitlab.com/o/r/-/blob/v1/packages/x/src/a.ts?plain=1#L12-L19",
    ];
    for href in links {
        assert_eq!(at(href), file("packages/x/src/a.ts", Some(12)), "{href}");
    }
}

#[test]
fn a_location_from_a_blob_link_is_marked_as_linked() {
    let link = blob_location("https://github.com/o/r/blob/v1/a.go#L1");
    assert!(link.is_some_and(|location| location.linked));
}

#[test]
fn a_go_submodule_tag_is_not_part_of_the_path() {
    let href = "https://github.com/o/r/blob/sub/v1.2.3/sub/lib.go#L2";
    assert_eq!(at(href), file("sub/lib.go", Some(2)));
    let deep = "https://github.com/o/r/blob/a/b/v1.2.3/a/b/lib.go#L2";
    assert_eq!(at(deep), file("a/b/lib.go", Some(2)));
    let vendored = "https://github.com/o/r/blob/main/vendor/lib/v1.2.3/x.ts#L2";
    assert_eq!(at(vendored), file("vendor/lib/v1.2.3/x.ts", Some(2)));
    let major = "https://github.com/o/r/blob/v2.0.0/v2/lib.go#L2";
    assert_eq!(at(major), file("v2/lib.go", Some(2)));
}

#[test]
fn a_blob_link_without_a_line_gives_the_file_alone() {
    let href = "https://github.com/o/r/blob/v1/a.go";
    assert_eq!(at(href), file("a.go", None));
}

#[test]
fn a_link_of_another_form_gives_nothing() {
    let links = [
        "https://bitbucket.org/o/r/src/v1/lib.go#lines-21",
        "/files/home/m/lib/lib.go#L21",
        "https://github.com/o/r/blob/v1",
        "https://github.com/o/r/blob/v1/",
    ];
    for href in links {
        assert_eq!(at(href), None, "{href}");
    }
}

#[test]
fn a_pull_request_ref_is_not_part_of_the_path() {
    let links = [
        "https://github.com/o/r/blob/refs/pull/12/merge/src/A.cs/#L5",
        "https://github.com/o/r/blob/pull/12/merge/src/A.cs/#L5",
        "https://github.com/o/r/blob/pull/12/head/src/A.cs#L5",
    ];
    for href in links {
        assert_eq!(at(href), file("src/A.cs", Some(5)), "{href}");
    }
}
