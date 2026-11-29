//! Parser tests for the .NET adapter.

use crate::common::parser::*;
use super_ast::model::*;

#[test]
fn sample_client_members_and_header() {
    let s = one(CLIENT);
    assert_eq!(s.language, "dotnet");
    assert_eq!(s.package, "Demo.Lib");
    assert_eq!(s.source.format_version.as_deref(), Some("docfx-raw-model"));
    let c = get(&s, "Demo.Lib.Client");
    assert_eq!(c.kind, Kind::Class);
    assert_eq!(c.visibility, Visibility::Public);
    let ctor = get(&s, "Demo.Lib.Client#.ctor(Demo.Lib.ITransport)");
    assert_eq!(ctor.kind, Kind::Constructor);
    assert_eq!(ctor.visibility, Visibility::Public);
    let p = ctor.signature.as_ref().unwrap().params[0].clone();
    assert_eq!(p.name, "transport");
    assert_eq!(p.kind, ParamKind::Positional);
    assert_eq!(p.ty.as_ref().unwrap().origin, Origin::Internal);
    assert_eq!(p.ty.as_ref().unwrap().target, None);
}

#[test]
fn leak_return_type_is_kept_with_origin() {
    let s = one(CLIENT);
    let peek = get(&s, "Demo.Lib.Client#Peek()");
    let ret = peek.signature.as_ref().unwrap().returns.as_ref().unwrap();
    assert_eq!(ret.text, "Demo.Lib.Internal.Plumbing");
    assert_eq!(ret.origin, Origin::Internal);
    assert!(s.symbols.iter().all(|x| x.id != "Dep.Headers"));
}

#[test]
fn external_return_type_is_external() {
    let s = one(CLIENT);
    let ret = get(&s, "Demo.Lib.Client#GetHeaders()")
        .signature
        .clone()
        .unwrap()
        .returns
        .unwrap();
    assert_eq!(ret.text, "Dep.Headers");
    assert_eq!(ret.origin, Origin::External);
}
