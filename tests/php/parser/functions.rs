//! Callables: constructors, namespace functions and deprecations.

use super::*;

#[test]
fn constructor_union_default() {
    let s = snap();
    let c = get(&s, "Zitadel\\Client\\AbstractApiClient::__construct()");
    assert_eq!(c.kind, Kind::Constructor);
    let p = &c.signature.as_ref().unwrap().params[0];
    assert!(p.optional);
    assert_eq!(p.default.as_deref(), Some("null"));
    let t = p.ty.as_ref().unwrap();
    assert_eq!(t.args.len(), 2);
    assert_eq!(t.args[1].text, "null");
    assert_eq!(t.nullable, Some(true));
}

#[test]
fn namespace_functions_become_function_symbols_with_their_parameters() {
    let input = r#"{"classes":[],"functions":[{"name":"N\\changed","returnByRef":true,"parameters":[{"name":"a","position":0,"byRef":true,"optional":false}]}]}"#;
    let s = adapt(input).unwrap();
    let f = get(&s, "N\\changed");
    assert_eq!(f.kind, Kind::Function);
    let sig = f.signature.as_ref().unwrap();
    assert_eq!(sig.params.len(), 1);
    assert_eq!(sig.params[0].kind, ParamKind::ByRef);
    assert!(!sig.params[0].optional);
    assert_eq!(f.ext.get("returns_by_ref"), Some(&json!(true)));
}

#[test]
fn deprecation_from_docblock_and_attribute() {
    let input = r#"{"classes":[{"name":"A\\B","kind":"class","docComment":"/**\n * @deprecated 2.0 use C\n */","methods":[{"name":"f","visibility":"public","attributes":[{"name":"Deprecated","args":{"message":"x"}}]}]}]}"#;
    let s = adapt(input).unwrap();
    let d = get(&s, "A\\B").deprecated.as_ref().unwrap();
    assert_eq!(d.since.as_deref(), Some("2.0"));
    assert_eq!(d.message.as_deref(), Some("use C"));
    assert_eq!(
        get(&s, "A\\B::f()")
            .deprecated
            .as_ref()
            .unwrap()
            .message
            .as_deref(),
        Some("x")
    );
}
