//! Unit tests for `param_list`, kept beside the code they check.

use super::*;

#[test]
fn a_heading_without_a_list_has_no_params() {
    assert!(ParamList::new("  ⇒ String").params().is_empty());
    assert!(ParamList::new("(a, b").params().is_empty());
}

#[test]
fn a_positional_keeps_its_default() {
    let p = ParamList::new("(loud = false)").params();
    assert_eq!(p[0].name, "loud");
    assert_eq!(p[0].default.as_deref(), Some("false"));
}

#[test]
fn a_keyword_keeps_its_colon_and_default() {
    let p = ParamList::new("(times: 3, flag:)").params();
    assert_eq!(p[0].name, "times:");
    assert_eq!(p[0].default.as_deref(), Some("3"));
    assert_eq!(p[1].name, "flag:");
    assert_eq!(p[1].default, None);
}

#[test]
fn splats_and_blocks_keep_their_prefix() {
    let p = ParamList::new("(*rest, **opts, &blk)").params();
    let names: Vec<&str> = p.iter().map(|x| x.name.as_str()).collect();
    assert_eq!(names, ["*rest", "**opts", "&blk"]);
}
