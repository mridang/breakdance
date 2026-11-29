//! TypeScript parser tests: json leak.

use crate::common::*;
use super_ast::model::*;
use super_ast::typescript::parser::adapt;

fn leak_demo_return<'a>(s: &'a Snapshot, id: &str) -> &'a TypeRef {
    sym(s, id)
        .signature
        .as_ref()
        .unwrap()
        .returns
        .as_ref()
        .expect("return type")
}

#[test]
fn leak_demo_internal_type_is_flagged_and_leaks_through_peek() {
    let s = adapt(LEAK_DEMO).unwrap();
    assert_eq!(s.package, "demo-lib");
    assert_eq!(sym(&s, "Internals").kind, Kind::Class);
    assert!(sym(&s, "Internals").internal);
    assert_eq!(sym(&s, "Internals").annotations, ["@internal"]);
    assert!(!sym(&s, "Client").internal);
    assert_eq!(sym(&s, "Client#peek()").visibility, Visibility::Public);
    let ret = leak_demo_return(&s, "Client#peek()");
    assert_eq!(ret.text, "Internals");
    assert_eq!(ret.origin, Origin::Internal);
    assert_eq!(ret.target.as_deref(), Some("Internals"));
}

#[test]
fn leak_demo_dependency_type_is_external() {
    let s = adapt(LEAK_DEMO).unwrap();
    let ret = leak_demo_return(&s, "Client#headers()");
    assert_eq!(ret.text, "Headers");
    assert_eq!(ret.origin, Origin::External);
    assert_eq!(ret.target, None);
    assert!(s.symbols.iter().all(|x| x.id != "Headers"));
}

#[test]
fn leak_demo_unexported_type_is_internal_without_symbol() {
    let s = adapt(LEAK_DEMO).unwrap();
    let ret = leak_demo_return(&s, "Client#hidden()");
    assert_eq!(ret.text, "Hidden");
    assert_eq!(ret.origin, Origin::Internal);
    assert_eq!(ret.target, None);
    assert!(s.symbols.iter().all(|x| x.id != "Hidden"));
}

#[test]
fn leak_demo_transport_interface_is_exposed_by_constructor() {
    let s = adapt(LEAK_DEMO).unwrap();
    assert_eq!(sym(&s, "Transport").kind, Kind::Interface);
    assert_eq!(sym(&s, "Transport").visibility, Visibility::Public);
    let ctor = sym(&s, "Client#constructor(Transport)");
    let ty = ctor.signature.as_ref().unwrap().params[0]
        .ty
        .as_ref()
        .unwrap();
    assert_eq!(ty.text, "Transport");
    assert_eq!(
        (ty.origin, ty.target.as_deref()),
        (Origin::Internal, Some("Transport"))
    );
}
