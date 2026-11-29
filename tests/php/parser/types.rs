//! Type references: origin, targets and type parameters.

use super::*;

#[test]
fn sample_type_missing_from_dump_is_internal_without_target() {
    let s = snap();
    let t = get(&s, "Zitadel\\Client\\AbstractApiClient::$transportOptions")
        .ty
        .as_ref()
        .unwrap();
    assert_eq!(t.text, "Zitadel\\Client\\TransportOptions");
    assert_eq!(t.origin, Origin::Internal);
    assert!(t.target.is_none());
}

#[test]
fn own_namespace_type_missing_from_dump_is_internal() {
    let input = r#"{"classes":[{"name":"A\\Box","kind":"class","properties":[{"name":"missing","visibility":"public","type":{"type":"A\\Missing","kind":"ReflectionNamedType","nullable":true}}]}]}"#;
    let s = adapt(input).unwrap();
    let t = get(&s, "A\\Box::$missing").ty.as_ref().unwrap();
    assert_eq!(t.origin, Origin::Internal);
    assert!(t.target.is_none());
    assert_eq!(t.nullable, Some(true));
}

#[test]
fn foreign_and_builtin_types_keep_their_origin() {
    let input = r#"{"classes":[{"name":"A\\Box","kind":"class","properties":[{"name":"foreign","visibility":"public","type":{"type":"Vendor\\Lib\\Thing","kind":"ReflectionNamedType","nullable":false}},{"name":"date","visibility":"public","type":{"type":"DateTime","kind":"ReflectionNamedType","nullable":false}},{"name":"text","visibility":"public","type":{"type":"string","kind":"ReflectionNamedType","nullable":false}}]}]}"#;
    let s = adapt(input).unwrap();
    let ty = |n: &str| get(&s, &format!("A\\Box::${n}")).ty.clone().unwrap();
    assert_eq!(ty("foreign").origin, Origin::External);
    assert_eq!(ty("date").origin, Origin::Builtin);
    assert_eq!(ty("text").origin, Origin::Builtin);
}

#[test]
fn type_params_in_scope_are_type_param_without_target() {
    let input = r#"{"classes":[{"name":"A\\Box","kind":"class","docComment":"/** @template T */","properties":[{"name":"value","visibility":"private","type":{"type":"T","kind":"ReflectionNamedType","nullable":false}}],"methods":[{"name":"map","visibility":"public","docComment":"/**\n * @template U\n * @param T $item\n * @return array<U>\n */","returnType":{"type":"array","nullable":false}}]}]}"#;
    let s = adapt(input).unwrap();
    assert_eq!(get(&s, "A\\Box").type_params[0].name, "T");
    let p = get(&s, "A\\Box::$value").ty.as_ref().unwrap();
    assert_eq!(p.origin, Origin::TypeParam);
    assert!(p.target.is_none());
    let m = get(&s, "A\\Box::map()");
    assert_eq!(m.type_params[0].name, "U");
    assert_eq!(m.ext["param_doc_types"]["item"]["origin"], "type_param");
    let r = &m.ext["return_doc_type"];
    assert_eq!(r["origin"], "builtin");
    assert_eq!(r["args"][0]["origin"], "type_param");
    assert!(r["args"][0]["target"].is_null());
}

#[test]
fn raw_input_fields_are_kept_in_ext() {
    let s = snap();
    let m = s
        .symbols
        .iter()
        .find(|x| x.ext.contains_key("returnType_kind"))
        .unwrap();
    assert_eq!(m.ext["returnType_kind"], "ReflectionNamedType");
    assert!(m.ext.contains_key("visibility"));
    assert!(!m.ext.contains_key("parameters") || m.ext["parameters"].is_array());
    assert!(
        s.symbols
            .iter()
            .any(|x| x.kind == Kind::Class && x.ext["kind"] == "class")
    );
}
