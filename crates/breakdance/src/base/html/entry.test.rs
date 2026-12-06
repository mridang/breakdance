//! Unit tests for `entry`, kept beside the private code they check.

use super::*;

#[test]
fn name_is_the_last_dotted_segment_of_the_path() {
    let e = Entry::new("function", "pkg.mod.run".into(), vec![], ());
    assert_eq!(e.name, "run");
    assert_eq!(e.path, "pkg.mod.run");
}

#[test]
fn a_path_without_a_dot_is_its_own_name() {
    assert_eq!(last_segment("run"), "run");
}

#[test]
fn a_new_entry_has_no_docs_bases_or_members() {
    let e = Entry::new("class", "A".into(), vec!["x".into()], 7);
    assert!(e.docs.is_none() && e.bases.is_empty() && e.members.is_empty());
    assert_eq!(e.labels, ["x"]);
    assert_eq!(e.sig, 7);
}
