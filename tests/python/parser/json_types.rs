//! Attribute, class and annotation types read from the Griffe JSON, and rejected input.

use crate::common::*;
use serde_json::Value;
use super_ast::model::*;
use super_ast::python::parser::adapt;

#[test]
fn attribute_value_type_and_kind() {
    let s = snap();
    let f = get(&s, "zitadel_client.configuration.Configuration.base_url");
    assert_eq!(f.kind, Kind::Field);
    assert_eq!(f.value.as_deref(), Some("'https://zitadel.com'"));
    assert!(f.docs.as_deref().unwrap().starts_with("The base URL"));
    let d = get(
        &s,
        "zitadel_client.configuration.Configuration.default_headers",
    );
    assert!(
        d.value
            .as_deref()
            .unwrap()
            .starts_with("field(default_factory=lambda: MappingProxyType(")
    );
}

#[test]
fn class_supertypes_and_annotations() {
    let s = snap();
    let c = get(&s, "zitadel_client.api_client.ApiClient");
    assert_eq!(c.kind, Kind::Protocol);
    assert_eq!(c.supertypes[0].relation, "extends");
    assert_eq!(c.supertypes[0].ty.text, "Protocol");
    assert_eq!(c.annotations, vec!["runtime_checkable"]);
    let d = get(&s, "zitadel_client.configuration.Configuration");
    assert!(d.modifiers.contains(&"dataclass".to_string()));
}

#[test]
fn deprecated_decorator_and_inheritance() {
    let json = mini(
        r#""Base":{"kind":"class","name":"Base","bases":[],"decorators":[],"members":{
                "run":{"kind":"function","name":"run","parameters":[{"name":"self","kind":"positional or keyword","annotation":null,"default":null},
                  {"name":"x","kind":"keyword-only","annotation":{"cls":"ExprBinOp","left":{"cls":"ExprName","name":"int"},"operator":"|","right":{"cls":"ExprName","name":"None"}},"default":"None"},
                  {"name":"args","kind":"variadic positional","annotation":null,"default":null}],
                  "returns":null,"labels":["async"],
                  "decorators":[{"value":{"cls":"ExprCall","function":{"cls":"ExprName","name":"deprecated"},"arguments":["'use go'"]}}]}}},
               "Child":{"kind":"class","name":"Child","bases":[{"cls":"ExprName","name":"Base"}],"decorators":[],"members":{}}"#,
    );
    let s = adapt(&json).unwrap();
    let run = get(&s, "pkg.Base.run");
    assert_eq!(
        run.deprecated.as_ref().unwrap().message.as_deref(),
        Some("use go")
    );
    assert_eq!(run.modifiers, vec!["async"]);
    let sig = run.signature.as_ref().unwrap();
    assert_eq!(sig.params[0].kind, ParamKind::KeywordOnly);
    assert_eq!(sig.params[0].ty.as_ref().unwrap().nullable, Some(true));
    assert_eq!(sig.params[0].ty.as_ref().unwrap().args.len(), 2);
    assert_eq!(sig.params[1].kind, ParamKind::Variadic);
    assert!(sig.params[1].optional);
    let inh = get(&s, "pkg.Child.run");
    assert_eq!(inh.ext["inherited_from"], Value::from("pkg.Base.run"));
    assert_eq!(inh.visibility, Visibility::Public);
    assert_eq!(
        get(&s, "pkg.Child").supertypes[0].ty.origin,
        Origin::Internal
    );
}

#[test]
fn raw_fields_are_kept_in_ext() {
    let s = snap();
    let m = s
        .symbols
        .iter()
        .find(|s| s.ext.contains_key("lineno"))
        .unwrap();
    assert!(m.ext.contains_key("endlineno"));
    assert!(m.ext.contains_key("analysis") || m.ext.contains_key("kind"));
}

#[test]
fn rejects_malformed_input() {
    assert!(adapt("not json").is_err());
    assert!(adapt("[]").is_err());
    assert!(adapt("{}").is_err());
    assert!(adapt(r#"{"p": 3}"#).is_err());
}
