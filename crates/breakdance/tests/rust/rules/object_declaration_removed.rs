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
