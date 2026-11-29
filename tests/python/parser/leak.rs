//! The leak demo read as Griffe JSON: private types, returned types and external dependencies.

use crate::common::*;
use super_ast::model::*;
use super_ast::python::parser::adapt;

const LEAK: &str = include_str!("../../fixtures/python/samples/leakdemo.json");

#[test]
fn leak_demo_private_type_is_private() {
    let s = adapt(LEAK).unwrap();
    assert_eq!(s.package, "demo_lib");
    assert_eq!(
        get(&s, "demo_lib._impl._Internals").visibility,
        Visibility::Private
    );
    assert_eq!(
        get(&s, "demo_lib.client.Client").visibility,
        Visibility::Public
    );
}

#[test]
fn leak_demo_private_type_is_returned_by_public_method() {
    let s = adapt(LEAK).unwrap();
    let peek = get(&s, "demo_lib.client.Client.peek");
    assert_eq!(peek.visibility, Visibility::Public);
    let ret = peek
        .signature
        .as_ref()
        .unwrap()
        .returns
        .as_ref()
        .expect("return type");
    assert_eq!(ret.text, "_Internals");
    assert_eq!(ret.origin, Origin::Internal);
    assert_eq!(ret.target.as_deref(), Some("demo_lib._impl._Internals"));
    assert_eq!(
        get(&s, "demo_lib._impl._Internals").visibility,
        Visibility::Private
    );
}

#[test]
fn leak_demo_dependency_type_is_external() {
    let s = adapt(LEAK).unwrap();
    let headers = get(&s, "demo_lib.client.Headers");
    assert_eq!(headers.ext["alias_of"], "dep.Headers");
    assert_eq!(headers.ext["target_origin"], "external");
    let ret = get(&s, "demo_lib.client.Client.headers")
        .signature
        .clone()
        .unwrap()
        .returns
        .unwrap();
    assert_eq!(ret.text, "Headers");
    assert_eq!(ret.origin, Origin::External);
    assert!(s.symbols.iter().all(|x| x.id != "dep.Headers"));
}

#[test]
fn leak_demo_protocol_is_exposed_by_init() {
    let s = adapt(LEAK).unwrap();
    assert_eq!(get(&s, "demo_lib.client.Transport").kind, Kind::Protocol);
    let init = get(&s, "demo_lib.client.Client.__init__");
    let param = &init.signature.as_ref().unwrap().params[0];
    assert_eq!(param.name, "t");
    let ty = param.ty.as_ref().expect("parameter type");
    assert_eq!(ty.text, "Transport");
    assert_eq!(ty.origin, Origin::Internal);
    assert_eq!(ty.target.as_deref(), Some("demo_lib.client.Transport"));
}
