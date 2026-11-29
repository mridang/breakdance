//! Parser tests for the .NET adapter.

use crate::common::parser::*;
use serde_json::json;
use super_ast::model::*;

#[test]
fn modifiers_and_visibility_come_from_csharp_text() {
    let raw = r#"{"type":"class","uid":"A.Box`1","assemblies":["A"],"namespace":{"uid":"A"},
      "syntax":{"content":[{"lang":"csharp","value":"[NullableContext(1)]\npublic abstract class Box<T> where T : class, new()"}],
        "typeParameters":[{"id":"T"}]},
      "children":[
        {"uid":"A.Box`1.Get(`0)","type":"method",
         "syntax":{"content":[{"lang":"csharp","value":"protected abstract T? Get(T key)"}],
           "parameters":[{"id":"key","type":{"uid":"{T}","fullName":[{"lang":"csharp","value":"T"}]}}],
           "return":{"type":{"uid":"{T}","fullName":[{"lang":"csharp","value":"T?"}]}}}},
        {"uid":"A.Box`1.Limit","type":"field",
         "syntax":{"content":[{"lang":"csharp","value":"public const int Limit = 10"}],
           "return":{"type":{"uid":"System.Int32","fullName":[{"lang":"csharp","value":"int"}]}}}},
        {"uid":"A.Box`1.Count","type":"property",
         "syntax":{"content":[{"lang":"csharp","value":"public static int Count { get; private set; }"}],
           "return":{"type":{"uid":"System.Int32","fullName":[{"lang":"csharp","value":"int"}]}}}}
      ]}"#;
    let s = one(raw);
    let b = get(&s, "A.Box`1");
    assert_eq!(b.name, "Box");
    assert_eq!(b.visibility, Visibility::Public);
    assert_eq!(b.modifiers, vec!["abstract"]);
    assert_eq!(b.type_params[0].name, "T");
    assert_eq!(b.type_params[0].bounds[0].text, "class");
    assert_eq!(b.type_params[0].bounds[0].origin, Origin::Builtin);
    assert_eq!(b.type_params[0].bounds[1].text, "new()");
    let g = get(&s, "A.Box`1#Get(T)");
    assert_eq!(g.visibility, Visibility::Protected);
    assert_eq!(g.modifiers, vec!["abstract"]);
    let r = g.signature.as_ref().unwrap().returns.as_ref().unwrap();
    assert_eq!(r.text, "T?");
    assert_eq!(r.origin, Origin::TypeParam);
    assert_eq!(r.nullable, Some(true));
    let limit = get(&s, "A.Box`1#Limit");
    assert_eq!(limit.kind, Kind::Constant);
    assert_eq!(limit.modifiers, vec!["const"]);
    assert_eq!(limit.value.as_deref(), Some("10"));
    assert_eq!(limit.visibility, Visibility::Public);
    let count = get(&s, "A.Box`1#Count");
    assert_eq!(count.modifiers, vec!["static"]);
    assert_eq!(count.ext["setter"], json!("private"));
    assert_eq!(count.ext["getter"], json!("public"));
}

#[test]
fn by_ref_keywords_and_defaults_come_from_text() {
    let raw = r#"{"type":"class","uid":"A.K","assemblies":["A"],"namespace":{"uid":"A"},
      "syntax":{"content":[{"lang":"csharp","value":"public class K"}]},
      "children":[
        {"uid":"A.K.Run(System.Int32@,System.Int32@,System.String)","type":"method",
         "syntax":{"content":[{"lang":"csharp","value":"public void Run(ref int a, out int b, string s = \"x,y\")"}],
           "parameters":[
             {"id":"a","type":{"uid":"System.Int32@","fullName":[{"lang":"csharp","value":"int"}]}},
             {"id":"b","type":{"uid":"System.Int32@","fullName":[{"lang":"csharp","value":"int"}]}},
             {"id":"s","type":{"uid":"System.String","fullName":[{"lang":"csharp","value":"string"}]}}]}}]}"#;
    let s = one(raw);
    let m = get(
        &s,
        "A.K#Run(ref System.Int32,out System.Int32,System.String)",
    );
    let ps = &m.signature.as_ref().unwrap().params;
    assert_eq!(ps[0].kind, ParamKind::ByRef);
    assert_eq!(ps[1].kind, ParamKind::Out);
    assert_eq!(ps[2].kind, ParamKind::Positional);
    assert!(ps[2].optional);
    assert_eq!(ps[2].default.as_deref(), Some("\"x,y\""));
    assert_eq!(m.visibility, Visibility::Public);
}

#[test]
fn defaults_follow_csharp_rules() {
    let raw = r#"{"type":"interface","uid":"A.I","assemblies":["A"],"namespace":{"uid":"A"},
      "syntax":{"content":[{"lang":"csharp","value":"public interface I"}]},
      "children":[
        {"uid":"A.I.Value","type":"property","syntax":{"content":[{"lang":"csharp","value":"int Value { get; }"}],
           "return":{"type":{"uid":"System.Int32","fullName":[{"lang":"csharp","value":"int"}]}}}},
        {"uid":"A.I.Run","type":"method","syntax":{"content":[{"lang":"csharp","value":"void Run()"}]}}]}"#;
    let s = one(raw);
    let v = get(&s, "A.I#Value");
    assert_eq!(v.visibility, Visibility::Public);
    assert_eq!(v.ext["default_visibility"], json!(true));
    assert_eq!(v.ext["getter"], json!("public"));
    assert_eq!(v.ext["setter"], json!(null));
    let r = get(&s, "A.I#Run()");
    assert_eq!(r.visibility, Visibility::Public);
    assert!(r.signature.as_ref().unwrap().returns.is_none());
}
