//! TypeScript rule tests: abstracts.

use crate::rules::helpers::*;
use crate::rules::runner::*;
use super_ast::languages::typescript::rules::abstracts::*;

#[test]
fn class_became_abstract_reports_the_class() {
    let old = snapshot(vec![class("Base")]);
    let mut base = class("Base");
    base.modifiers.push("abstract".into());
    let findings = run(&ClassBecameAbstract, &old, &snapshot(vec![base]));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].message, "Base became abstract");
}

#[test]
fn method_became_abstract_reports_the_method() {
    let old = client(callable(Some("Client"), "send", &[], None));
    let mut send = callable(Some("Client"), "send", &[], None);
    send.modifiers.push("abstract".into());
    let findings = run(&MethodBecameAbstract, &old, &client(send));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].message, "Client.send became abstract");
}
