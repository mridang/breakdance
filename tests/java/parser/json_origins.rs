//! Type origins read from a JSON dump: builtin, external, type parameter and unknown.

use crate::common::*;
use super_ast::java::parser::adapt;
use super_ast::model::*;

const ORIGINS: &str = r#"{"format":"java-api/1","types":[
  {"kind":"CLASS","qualifiedName":"com.zitadel.Box","typeParameters":[{"name":"T"}],
   "members":[{"kind":"FIELD","name":"w","modifiers":["private"],"type":"org.example.Widget<T>"}]},
  {"kind":"CLASS","qualifiedName":"com.zitadel.Plain",
   "members":[{"kind":"FIELD","name":"b","modifiers":["private"],"type":"Widget"}]}]}"#;

#[test]
fn a_stdlib_type_is_builtin_with_builtin_arguments() {
    let s = snap();
    let send = get(
        &s,
        "com.zitadel.ApiClient#sendRequest(java.lang.String,java.lang.String,java.util.Map,java.lang.Object)",
    );
    let headers = send.signature.as_ref().unwrap().params[2]
        .ty
        .as_ref()
        .unwrap();
    assert_eq!(headers.origin, Origin::Builtin);
    assert_eq!(headers.args[0].origin, Origin::Builtin);
}

#[test]
fn a_foreign_qualified_type_is_external_and_keeps_its_type_parameter() {
    let s = adapt(ORIGINS).unwrap();
    let foreign = get(&s, "com.zitadel.Box#w").ty.as_ref().unwrap();
    assert_eq!(foreign.origin, Origin::External);
    assert_eq!(foreign.args[0].origin, Origin::TypeParam);
}

#[test]
fn a_bare_name_outside_any_scope_is_unknown() {
    let s = adapt(ORIGINS).unwrap();
    let bare = get(&s, "com.zitadel.Plain#b").ty.as_ref().unwrap();
    assert_eq!(bare.origin, Origin::Unknown);
}

#[test]
fn errors() {
    assert!(adapt("not json").is_err());
    assert!(adapt(r#"{"format":"other/1","types":[]}"#).is_err());
    let s = adapt(r#"{"format":"java-api/1","types":[]}"#).unwrap();
    assert!(s.symbols.is_empty());
}
