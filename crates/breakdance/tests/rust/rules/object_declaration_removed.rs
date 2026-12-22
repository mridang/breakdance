//! Rule tests for `OBJECT_DECLARATION_REMOVED` on Rust: each case reads the rustdoc pages of the
//! `changes` fixture crate before and after a change and checks what the rule reports.

use crate::common::*;

#[test]
fn a_removed_associated_constant_of_an_inherent_impl_is_named_by_its_own_name() {
    let findings = changes();
    let removed = found(&findings, "OBJECT_DECLARATION_REMOVED", "fx::Assoc::GONE");
    assert_eq!(removed.len(), 1, "{findings:?}");
    assert_eq!(
        removed[0].message,
        "The constant GONE was removed. Code that uses it fails."
    );
}

#[test]
fn a_kept_associated_constant_of_an_inherent_impl_is_not_reported() {
    let findings = changes();
    assert!(!findings.iter().any(|f| f.symbol == "fx::Assoc::KEEP"));
}

#[test]
fn an_item_renamed_with_its_old_name_kept_as_a_re_export_is_not_removed() {
    let findings = compat();
    assert!(
        !findings.iter().any(|f| f.symbol == "cx::renamed"),
        "{findings:?}"
    );
    assert!(
        !findings.iter().any(|f| f.symbol == "cx::Moved"),
        "{findings:?}"
    );
}

#[test]
fn a_member_the_item_behind_a_re_export_lost_is_still_removed() {
    let findings = compat();
    let reported = reported(&findings, "OBJECT_DECLARATION_REMOVED");
    assert_eq!(
        reported,
        [
            "cx::GoneS",
            "cx::Moved.gone",
            "cx::MovedBare",
            "cx::nb2::gl3::H2",
            "cx::nb2::oldgone"
        ],
        "{findings:?}"
    );
}

#[test]
fn a_module_renamed_without_an_alias_is_still_removed() {
    let findings = compat();
    assert_eq!(
        found(&findings, "OBJECT_DECLARATION_REMOVED", "cx::nb2::oldgone").len(),
        1,
        "{findings:?}"
    );
    assert!(
        found(&findings, "OBJECT_DECLARATION_REMOVED", "cx::nb2::oldmod").is_empty(),
        "{findings:?}"
    );
}
