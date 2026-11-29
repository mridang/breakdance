//! JSON dump tests: deprecation, internal marks, overloads and aliases, and the malformed inputs that must fail.

use crate::common::sym;
use super_ast::model::*;
use super_ast::ruby::parser::adapt;

#[test]
fn deprecated_internal_overloads_alias_and_yard_only() {
    let j = r#"{"format_version":1,"yard":[{"kind":"module","path":"M","file":"lib/m.rb","docstring":"hidden :nodoc:","methods":[
      {"name":"old","scope":"instance","visibility":"public","params":[{"name":"a","default":"1"},{"name":"k:","default":null},{"name":"*r","default":null},{"name":"&b","default":null}],
       "deprecated":true,"docstring":"Old.","tags":[{"tag":"deprecated","text":"use new"},{"tag":"param","name":"a","types":["Boolean"],"text":""},{"tag":"return","types":["Array<String>","nil"],"text":""},{"tag":"since","text":"1.2"}]}]},
      {"kind":"class","path":"M::C","file":"spec/c.rb"}],
      "rbs":[{"kind":"module","name":"M","file":"sig/m.rbs","members":[
        {"member":"method","name":"two","kind":"instance","visibility":"public","overloads":["[T < Object] (T x) { (T) -> void } -> T","() -> void"],"deprecated":true},
        {"member":"alias","name":"deux","old":"two"}]},{"file":"sig/bad.rbs","error":"boom"}]}"#;
    let a = adapt(j).unwrap();
    assert!(a.symbols.iter().all(|s| s.id != "M::C"));
    assert!(sym(&a, "M").internal && sym(&a, "M#old").internal);
    let o = sym(&a, "M#old");
    assert_eq!(
        o.deprecated.as_ref().unwrap().message.as_deref(),
        Some("use new")
    );
    assert_eq!(o.annotations, vec!["@since 1.2"]);
    let sig = o.signature.as_ref().unwrap();
    assert_eq!(sig.params[0].default.as_deref(), Some("1"));
    assert_eq!(sig.params[0].ty.as_ref().unwrap().text, "bool");
    assert_eq!(sig.params[1].kind, ParamKind::KeywordOnly);
    assert!(!sig.params[1].optional);
    assert_eq!(sig.params[2].kind, ParamKind::Variadic);
    assert_eq!(sig.params[3].kind, ParamKind::Block);
    assert_eq!(sig.returns.as_ref().unwrap().text, "Array[String] | nil");
    let t = sym(&a, "M#two");
    assert!(t.deprecated.is_some());
    assert_eq!(t.type_params[0].name, "T");
    assert_eq!(t.ext["rbs_overloads"].as_array().unwrap().len(), 2);
    let sg = t.signature.as_ref().unwrap();
    assert_eq!(sg.params[1].kind, ParamKind::Block);
    assert_eq!(sg.params[1].ty.as_ref().unwrap().text, "^(T) -> void");
    assert_eq!(sym(&a, "M#deux").ext["alias_of"], "two");
    assert_eq!(a.unresolved.len(), 1);
    assert!(a.unresolved[0].reason.contains("boom"));
}

#[test]
fn malformed_input_is_an_error() {
    assert!(adapt("not json").is_err());
    assert!(adapt("{}").is_err());
    assert!(adapt(r#"{"format_version":2,"yard":[]}"#).is_err());
    assert!(adapt(r#"{"yard":{"a":1}}"#).is_err());
}
