//! Parser tests for the .NET adapter.

use crate::common::parser::*;
use super_ast::model::*;

#[test]
fn generic_method_and_positional_references() {
    let raw = r#"{"type":"class","uid":"A.Repo`1","assemblies":["A"],"namespace":{"uid":"A"},
      "syntax":{"content":[{"lang":"csharp","value":"public class Repo<T>"}],"typeParameters":[{"id":"T"}]},
      "children":[
        {"uid":"A.Repo`1.Make``1(``0,System.Collections.Generic.List{`0})","type":"method",
         "syntax":{"content":[{"lang":"csharp","value":"public TOut Make<TOut>(TOut x, List<T> y) where TOut : notnull"}],
           "typeParameters":[{"id":"TOut"}],
           "parameters":[
             {"id":"x","type":{"uid":"``0","fullName":[{"lang":"csharp","value":"TOut"}]}},
             {"id":"y","type":{"uid":"System.Collections.Generic.List{`0}","fullName":[{"lang":"csharp","value":"List<T>"}]}}],
           "return":{"type":{"uid":"``0","fullName":[{"lang":"csharp","value":"TOut"}]}}}}]}"#;
    let s = one(raw);
    let m = get(
        &s,
        "A.Repo`1#Make``1(TOut,System.Collections.Generic.List<T>)",
    );
    assert_eq!(m.name, "Make");
    assert_eq!(m.type_params[0].name, "TOut");
    assert_eq!(m.type_params[0].bounds[0].text, "notnull");
    let sig = m.signature.as_ref().unwrap();
    assert_eq!(
        sig.params[1].ty.as_ref().unwrap().args[0].origin,
        Origin::TypeParam
    );
    assert_eq!(sig.returns.as_ref().unwrap().origin, Origin::TypeParam);
}

#[test]
fn nullability_uses_question_mark_and_context() {
    let raw = r#"{"type":"class","uid":"A.N","assemblies":["A"],"namespace":{"uid":"A"},
      "attributes":[{"type":"System.Runtime.CompilerServices.NullableContextAttribute","arguments":[{"type":"System.Byte","value":1}]}],
      "syntax":{"content":[{"lang":"csharp","value":"public class N"}]},
      "children":[
        {"uid":"A.N.Pick(System.String,System.String)","type":"method",
         "syntax":{"content":[{"lang":"csharp","value":"public string? Pick(string a, int? b)"}],
           "parameters":[
             {"id":"a","type":{"uid":"System.String","fullName":[{"lang":"csharp","value":"string"}]}},
             {"id":"b","type":{"uid":"System.Nullable{System.Int32}","fullName":[{"lang":"csharp","value":"int?"}]}}],
           "return":{"type":{"uid":"System.String","fullName":[{"lang":"csharp","value":"string?"}]}}}}]}"#;
    let s = one(raw);
    let m = get(&s, "A.N#Pick(System.String,System.Nullable<System.Int32>)");
    let sig = m.signature.as_ref().unwrap();
    assert_eq!(sig.params[0].ty.as_ref().unwrap().nullable, Some(false));
    assert_eq!(sig.params[1].ty.as_ref().unwrap().nullable, Some(true));
    assert_eq!(sig.params[1].ty.as_ref().unwrap().text, "System.Int32?");
    assert_eq!(sig.returns.as_ref().unwrap().nullable, Some(true));
}
