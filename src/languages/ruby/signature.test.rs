//! Unit tests for `signature`, kept beside the code they check.

use super::*;

#[test]
fn a_heading_without_a_list_has_no_params() {
    assert!(heading_params("  ⇒ String").is_empty());
    assert!(heading_params("(a, b").is_empty());
}

#[test]
fn a_positional_keeps_its_default() {
    let p = heading_params("(loud = false)");
    assert_eq!(p[0].name, "loud");
    assert_eq!(p[0].default.as_deref(), Some("false"));
}

#[test]
fn a_keyword_keeps_its_colon_and_default() {
    let p = heading_params("(times: 3, flag:)");
    assert_eq!(p[0].name, "times:");
    assert_eq!(p[0].default.as_deref(), Some("3"));
    assert_eq!(p[1].name, "flag:");
    assert_eq!(p[1].default, None);
}

#[test]
fn splats_and_blocks_keep_their_prefix() {
    let p = heading_params("(*rest, **opts, &blk)");
    let names: Vec<&str> = p.iter().map(|x| x.name.as_str()).collect();
    assert_eq!(names, ["*rest", "**opts", "&blk"]);
}
