//! TypeScript rule tests: interfaces.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use super_ast::languages::typescript::rules::interfaces::*;
use super_ast::model::*;

#[test]
fn interface_member_added_reports_a_new_required_member() {
    let opts = || member(None, "Opts", Kind::Interface);
    let old = snapshot(vec![opts()]);
    let new = snapshot(vec![opts(), property("Opts", "timeout", false, false)]);
    let findings = run(&InterfaceMemberAdded, &old, &new);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].symbol, "Opts.timeout");
}

#[test]
fn interface_member_added_ignores_an_optional_member() {
    let opts = || member(None, "Opts", Kind::Interface);
    let old = snapshot(vec![opts()]);
    let new = snapshot(vec![opts(), property("Opts", "timeout", true, false)]);
    assert!(run(&InterfaceMemberAdded, &old, &new).is_empty());
}
