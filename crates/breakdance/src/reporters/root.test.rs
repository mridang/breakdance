//! Unit tests for `root`, kept beside the code they check.

use super::*;

#[test]
fn without_a_root_a_path_is_left_as_it_is() {
    assert_eq!(SourceRoot::new(None).join("./src\\a.go"), "./src\\a.go");
}

#[test]
fn a_root_is_joined_in_front_of_the_path() {
    let root = SourceRoot::new(Some("packages/lib"));
    assert_eq!(root.join("src/a.go"), "packages/lib/src/a.go");
}

#[test]
fn the_joined_path_has_no_dot_or_empty_segments_and_only_forward_slashes() {
    let root = SourceRoot::new(Some("./packages\\lib/"));
    assert_eq!(root.join("./src//a.go"), "packages/lib/src/a.go");
}

#[test]
fn an_absolute_root_keeps_its_leading_slash() {
    let root = SourceRoot::new(Some("/repo/./pkg"));
    assert_eq!(root.join("a.go"), "/repo/pkg/a.go");
}

#[test]
fn a_dot_root_with_a_dot_path_is_a_single_dot() {
    assert_eq!(SourceRoot::new(Some(".")).join("."), ".");
}

#[test]
fn join_opt_leaves_a_missing_path_missing() {
    let root = SourceRoot::new(Some("pkg"));
    assert_eq!(root.join_opt(None), None);
    assert_eq!(root.join_opt(Some("a.go".into())), Some("pkg/a.go".into()));
}

#[test]
fn the_root_comes_from_the_last_source_root_flag() {
    let args: Vec<String> = ["x", "--source-root", "a", "--source-root", "b", "y"]
        .iter()
        .map(|arg| arg.to_string())
        .collect();
    assert_eq!(SourceRoot::from_args(&args), SourceRoot::new(Some("b")));
    assert_eq!(SourceRoot::from_args(&args[..1]), SourceRoot::new(None));
}

#[test]
fn a_path_that_already_starts_with_the_root_does_not_get_it_twice() {
    let root = SourceRoot::new(Some("./packages/lib/"));
    assert_eq!(root.join("packages/lib/src/a.go"), "packages/lib/src/a.go");
    assert_eq!(
        root.join("packages/library/a.go"),
        "packages/lib/packages/library/a.go"
    );
}
