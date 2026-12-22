//! The Ruby removal rule tests: inherited and moved members are not removals, and a removed class
//! is.

use super::fixtures::*;
use crate::common::{rdoc_call_seq_method, rdoc_method, rdoc_page};
use breakdance::languages::ruby::parser::adapt_html;
use breakdance::model::Kind;

#[test]
fn a_method_moved_to_the_superclass_is_not_a_removal() {
    let old = snapshot(vec![
        class("Client", None),
        method("Client", "hello", ModelVisibility::Public, vec![]),
    ]);
    let new = snapshot(vec![
        class("Base", None),
        method("Base", "hello", ModelVisibility::Public, vec![]),
        class("Client", Some("Base")),
    ]);
    assert!(run("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty());
}

#[test]
fn a_method_missing_from_every_ancestor_is_a_removal() {
    let old = snapshot(vec![
        class("Client", None),
        method("Client", "hello", ModelVisibility::Public, vec![]),
    ]);
    let new = snapshot(vec![class("Base", None), class("Client", Some("Base"))]);
    let found = run("OBJECT_DECLARATION_REMOVED", &old, &new);
    assert_eq!(
        messages(&found),
        ["The method hello was removed. Code that uses it fails."]
    );
    assert_eq!(found[0].rule, "OBJECT_DECLARATION_REMOVED");
    let fact = &found[0].facts;
    assert_eq!(fact.code, Code::DeclarationRemoved);
    assert_eq!(
        (fact.kind.as_str(), fact.name.as_str()),
        ("method", "hello")
    );
    assert_eq!(fact.owner.as_deref(), Some("Client"));
    assert_eq!(fact.package.as_deref(), Some("DemoLib"));
}

#[test]
fn a_removed_class_is_still_a_removal() {
    let old = snapshot(vec![class("Client", None)]);
    let new = snapshot(vec![]);
    assert_eq!(run("OBJECT_DECLARATION_REMOVED", &old, &new).len(), 1);
}

#[test]
fn a_method_changing_scope_is_not_an_object_removal() {
    let old = snapshot(vec![method(
        "Client",
        "build",
        ModelVisibility::Public,
        vec![],
    )]);
    let new = snapshot(vec![singleton("Client", "build")]);
    assert!(run("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty());
}

#[test]
fn a_findings_namespace_is_the_enclosing_module() {
    let mut module = class("DemoLib", None);
    module.kind = Kind::Mixin;
    let mut client = class("DemoLib::Client", None);
    client.parent = Some("DemoLib".into());
    let old = snapshot(vec![
        module.clone(),
        client.clone(),
        method("DemoLib::Client", "hello", ModelVisibility::Public, vec![]),
    ]);
    let new = snapshot(vec![module, client]);

    let found = run("OBJECT_DECLARATION_REMOVED", &old, &new);

    assert_eq!(found[0].facts.namespace.as_deref(), Some("DemoLib"));
}

#[test]
fn adding_a_call_seq_to_a_method_is_not_a_removal() {
    let old = adapt_html(&[&rdoc_page(
        "YieldDoc",
        &rdoc_method("run", "()", "def run; end"),
    )])
    .unwrap();
    let new = adapt_html(&[&rdoc_page(
        "YieldDoc",
        &rdoc_call_seq_method("run", "def run; end"),
    )])
    .unwrap();
    assert!(run("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty());
    assert!(run("PARAMETER_DECLARATION_REMOVED", &old, &new).is_empty());
    assert!(run("PARAMETER_REQUIRED_ADDED", &old, &new).is_empty());
}

#[test]
fn a_method_with_a_call_seq_that_is_removed_is_still_a_removal() {
    let old = adapt_html(&[&rdoc_page(
        "YieldDoc",
        &rdoc_call_seq_method("run", "def run; end"),
    )])
    .unwrap();
    let new = adapt_html(&[&rdoc_page("YieldDoc", "")]).unwrap();
    assert_eq!(run("OBJECT_DECLARATION_REMOVED", &old, &new).len(), 1);
}

#[test]
fn a_call_seq_method_that_gains_a_required_parameter_is_still_reported() {
    let page = |def: &str| adapt_html(&[&rdoc_page("YieldDoc", &rdoc_call_seq_method("run", def))]);
    let (old, new) = (
        page("def run(a); end").unwrap(),
        page("def run(a, b); end").unwrap(),
    );
    assert_eq!(run("PARAMETER_REQUIRED_ADDED", &old, &new).len(), 1);
}

#[test]
fn a_call_seq_method_that_loses_a_parameter_is_still_reported() {
    let old = adapt_html(&[&rdoc_page(
        "YieldDoc",
        &rdoc_method("run", "(a, b)", "def run(a, b); end"),
    )])
    .unwrap();
    let new = adapt_html(&[&rdoc_page(
        "YieldDoc",
        &rdoc_call_seq_method("run", "def run(a); end"),
    )])
    .unwrap();
    assert_eq!(run("PARAMETER_DECLARATION_REMOVED", &old, &new).len(), 1);
}
