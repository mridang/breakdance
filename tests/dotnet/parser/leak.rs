//! Parser tests for the .NET adapter.

use crate::common::parser::*;
use serde_json::json;
use super_ast::model::*;

#[test]
fn leak_demo_hidden_type_is_flagged_internal() {
    let s = leak();
    let p = get(&s, "Demo.Lib.Internal.Plumbing");
    assert!(p.internal, "EditorBrowsable(Never) must set internal");
    assert_eq!(p.deprecated, None);
    let c = get(&s, "Demo.Lib.Internal.Cache");
    assert_eq!(c.visibility, Visibility::Internal);
    assert!(c.modifiers.contains(&"sealed".to_string()));
}

#[test]
fn leak_demo_peek_returns_hidden_type() {
    let s = leak();
    let peek = get(&s, "Demo.Lib.Client#Peek()");
    assert_eq!(peek.visibility, Visibility::Public);
    let ret = peek.signature.as_ref().unwrap().returns.as_ref().unwrap();
    assert_eq!(ret.text, "Demo.Lib.Internal.Plumbing");
    assert_eq!(ret.origin, Origin::Internal);
    assert_eq!(ret.target.as_deref(), Some("Demo.Lib.Internal.Plumbing"));
}

#[test]
fn leak_demo_internal_member_is_kept_with_visibility() {
    let s = leak();
    let warm = get(&s, "Demo.Lib.Client#Warm()");
    assert_eq!(warm.visibility, Visibility::Internal);
    assert_eq!(warm.ext["accessibility"], json!("internal"));
}

#[test]
fn leak_demo_dependency_type_is_external() {
    let s = leak();
    let ret = get(&s, "Demo.Lib.Client#GetHeaders()")
        .signature
        .clone()
        .unwrap()
        .returns
        .unwrap();
    assert_eq!(ret.text, "Dep.Headers");
    assert_eq!(ret.origin, Origin::External);
    assert!(s.symbols.iter().all(|x| x.id != "Dep.Headers"));
}

#[test]
fn leak_demo_transport_interface_is_exposed_and_namespaces_skipped() {
    let s = leak();
    assert_eq!(get(&s, "Demo.Lib.ITransport").kind, Kind::Interface);
    let ctor = get(&s, "Demo.Lib.Client#.ctor(Demo.Lib.ITransport)");
    assert_eq!(
        ctor.signature.as_ref().unwrap().params[0]
            .ty
            .as_ref()
            .unwrap()
            .target
            .as_deref(),
        Some("Demo.Lib.ITransport")
    );
    assert!(
        s.symbols
            .iter()
            .all(|x| x.id != "Demo.Lib" && x.id != "Demo.Lib.Internal")
    );
    assert!(s.symbols.iter().all(|x| x.kind != Kind::Package));
}
