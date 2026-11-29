//! JSON leak demo: which declarations and types leak through the public API.

use crate::common::*;
use serde_json::json;
use super_ast::dart::parser::adapt;
use super_ast::model::*;

#[test]
fn leak_demo_private_class_is_private() {
    let s = adapt(LEAK).unwrap();
    let p = get(&s, &format!("{LIB}#_Internals"));
    assert_eq!(p.kind, Kind::Class);
    assert_eq!(p.visibility, Visibility::Private);
}

#[test]
fn leak_demo_unexported_class_is_internal() {
    let s = adapt(LEAK).unwrap();
    let h = get(&s, "package:demo_lib/src/hidden.dart#Hidden");
    assert_eq!(h.visibility, Visibility::Internal);
    assert_eq!(h.ext["exported"], json!(false));
    assert!(s.symbols.iter().all(|x| x.id != format!("{LIB}#Hidden")));
}

#[test]
fn leak_demo_peek_and_hidden_return_non_public_classes() {
    let s = adapt(LEAK).unwrap();
    let peek = ret_of(&s, &format!("{LIB}#Client.peek"));
    assert_eq!(peek.text, "_Internals");
    assert_eq!(peek.origin, Origin::Internal);
    assert_eq!(
        peek.target.as_deref(),
        Some(format!("{LIB}#_Internals").as_str())
    );
    let hidden = ret_of(&s, &format!("{LIB}#Client.hidden"));
    assert_eq!(hidden.origin, Origin::Internal);
    assert_eq!(
        hidden.target.as_deref(),
        Some("package:demo_lib/src/hidden.dart#Hidden")
    );
}

#[test]
fn leak_demo_dependency_type_is_external_with_its_library() {
    let s = adapt(LEAK).unwrap();
    let ret = ret_of(&s, &format!("{LIB}#Client.headers"));
    assert_eq!(ret.text, "Headers");
    assert_eq!(ret.origin, Origin::External);
    assert_eq!(ret.target.as_deref(), Some("package:dep/dep.dart#Headers"));
    assert!(s.symbols.iter().all(|x| x.name != "Headers"));
}

#[test]
fn leak_demo_transport_interface_is_exposed() {
    let s = adapt(LEAK).unwrap();
    assert_eq!(get(&s, &format!("{LIB}#Transport")).kind, Kind::Interface);
    let ctor = get(&s, &format!("{LIB}#Client.new"));
    let p = &ctor.signature.as_ref().unwrap().params[0];
    assert_eq!(
        p.ty.as_ref().unwrap().target.as_deref(),
        Some(format!("{LIB}#Transport").as_str())
    );
}

#[test]
fn leak_demo_builtins_come_from_dart_core() {
    let s = adapt(LEAK).unwrap();
    let fetch = ret_of(&s, &format!("{LIB}#Client.fetch"));
    assert_eq!(fetch.origin, Origin::Internal);
    let send = get(&s, &format!("{LIB}#Transport.send"));
    assert_eq!(
        send.signature
            .as_ref()
            .unwrap()
            .returns
            .as_ref()
            .unwrap()
            .origin,
        Origin::Builtin
    );
}
