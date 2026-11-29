//! The leak demo JSON: hidden, dependency and transport types.

use crate::common::*;
use super_ast::java::parser::adapt;
use super_ast::model::*;

#[test]
fn leakdemo_hidden_type_is_internal() {
    let s = adapt(LEAK).unwrap();
    assert_eq!(s.package, "demo.lib");
    assert_eq!(
        get(&s, "demo.lib.Internals").visibility,
        Visibility::Internal
    );
    assert_eq!(get(&s, "demo.lib.Client").visibility, Visibility::Public);
    let peek = get(&s, "demo.lib.Client#peek()");
    assert_eq!(peek.visibility, Visibility::Public);
    let ret = peek
        .signature
        .as_ref()
        .unwrap()
        .returns
        .as_ref()
        .expect("return type");
    assert_eq!(ret.text, "demo.lib.Internals");
    assert_eq!(ret.origin, Origin::Internal);
    assert_eq!(ret.target.as_deref(), Some("demo.lib.Internals"));
}

#[test]
fn leakdemo_dependency_type_is_external() {
    let s = adapt(LEAK).unwrap();
    let ret = get(&s, "demo.lib.Client#headers()")
        .signature
        .clone()
        .unwrap()
        .returns
        .unwrap();
    assert_eq!(ret.text, "dep.Headers");
    assert_eq!(ret.origin, Origin::External);
    assert!(s.symbols.iter().all(|x| x.id != "dep.Headers"));
}

#[test]
fn leakdemo_transport_interface_is_exposed() {
    let s = adapt(LEAK).unwrap();
    assert_eq!(get(&s, "demo.lib.Transport").kind, Kind::Interface);
    let ctor = get(&s, "demo.lib.Client#<init>(demo.lib.Transport)");
    assert_eq!(
        ctor.signature.as_ref().unwrap().params[0]
            .ty
            .as_ref()
            .unwrap()
            .target
            .as_deref(),
        Some("demo.lib.Transport")
    );
}
