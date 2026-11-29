//! Parser tests for the .NET adapter.

use crate::common::parser::*;
use serde_json::json;
use super_ast::dotnet::parser::adapt_many;
use super_ast::model::*;

#[test]
fn enum_values_and_flags() {
    let raw = r#"{"type":"enum","uid":"A.Flags","assemblies":["A"],"namespace":{"uid":"A"},
      "attributes":[{"type":"System.FlagsAttribute","arguments":[]}],
      "syntax":{"content":[{"lang":"csharp","value":"[Flags]\npublic enum Flags : byte"}]},
      "children":[
        {"uid":"A.Flags.None","type":"field","syntax":{"content":[{"lang":"csharp","value":"None = 0"}]}},
        {"uid":"A.Flags.A","type":"field","syntax":{"content":[{"lang":"csharp","value":"A = 4"}]}},
        {"uid":"A.Flags.B","type":"field","syntax":{"content":[{"lang":"csharp","value":"B"}]}}]}"#;
    let s = one(raw);
    let e = get(&s, "A.Flags");
    assert_eq!(e.ext["underlying_type"], json!("System.Byte"));
    assert_eq!(e.ext["flags"], json!(true));
    assert_eq!(get(&s, "A.Flags#A").value.as_deref(), Some("4"));
    let b = get(&s, "A.Flags#B");
    assert_eq!(b.kind, Kind::EnumCase);
    assert_eq!(b.value.as_deref(), Some("5"));
    assert_eq!(b.ext["implicit_value"], json!(true));
}

#[test]
fn obsolete_and_editor_browsable_map_to_flags() {
    let raw = r#"{"type":"class","uid":"A.C","assemblies":["A"],"namespace":{"uid":"A"},
      "syntax":{"content":[{"lang":"csharp","value":"public class C"}]},
      "children":[
        {"uid":"A.C.Old","type":"method","syntax":{"content":[{"lang":"csharp","value":"[Obsolete(\"use New\", true)]\npublic void Old()"}]},
         "attributes":[{"type":"System.ObsoleteAttribute","arguments":[{"type":"System.String","value":"use New"},{"type":"System.Boolean","value":true}]}]},
        {"uid":"A.C.Hidden","type":"method","syntax":{"content":[{"lang":"csharp","value":"[EditorBrowsable(EditorBrowsableState.Never)]\npublic void Hidden()"}]},
         "attributes":[{"type":"System.ComponentModel.EditorBrowsableAttribute","arguments":[{"type":"System.ComponentModel.EditorBrowsableState","value":1}]}]}]}"#;
    let s = one(raw);
    let o = get(&s, "A.C#Old()");
    let d = o.deprecated.as_ref().unwrap();
    assert_eq!(d.message.as_deref(), Some("use New"));
    assert!(d.for_removal);
    assert!(o.annotations[0].starts_with("System.ObsoleteAttribute("));
    assert!(get(&s, "A.C#Hidden()").internal);
}

#[test]
fn nested_types_and_compiler_members() {
    let outer = r#"{"type":"class","uid":"A.Outer","assemblies":["A"],"namespace":{"uid":"A"},
      "syntax":{"content":[{"lang":"csharp","value":"public class Outer"}]},"children":[]}"#;
    let inner = r#"{"type":"class","uid":"A.Outer.Inner","assemblies":["A"],"parent":{"uid":"A.Outer"},"namespace":{"uid":"A"},
      "syntax":{"content":[{"lang":"csharp","value":"internal class Inner"}]},
      "children":[{"uid":"A.Outer.Inner.<Clone>$","type":"method","syntax":{"content":[{"lang":"csharp","value":"public void <Clone>$()"}]}}]}"#;
    let s = adapt_many(&[outer, inner]).unwrap_or_else(|e| panic!("{e:#}"));
    let inner = get(&s, "A.Outer.Inner");
    assert_eq!(inner.parent.as_deref(), Some("A.Outer"));
    assert_eq!(inner.name, "Inner");
    assert_eq!(inner.visibility, Visibility::Internal);
    assert!(s.symbols.iter().all(|x| !x.id.contains('<')));
}

#[test]
fn delegate_invoke_goes_on_the_type() {
    let raw = r#"{"type":"delegate","uid":"A.Handler","assemblies":["A"],"namespace":{"uid":"A"},
      "syntax":{"content":[{"lang":"csharp","value":"public delegate void Handler(object sender, int n)"}]},
      "children":[
        {"uid":"A.Handler.Invoke(System.Object,System.Int32)","type":"method",
         "syntax":{"content":[{"lang":"csharp","value":"public virtual void Invoke(object sender, int n)"}],
           "parameters":[{"id":"sender","type":{"uid":"System.Object"}},{"id":"n","type":{"uid":"System.Int32"}}]}},
        {"uid":"A.Handler.BeginInvoke(System.Object)","type":"method","syntax":{"content":[{"lang":"csharp","value":"public virtual IAsyncResult BeginInvoke(object sender)"}]}}]}"#;
    let s = one(raw);
    assert_eq!(s.symbols.len(), 1);
    let d = get(&s, "A.Handler");
    assert_eq!(d.kind, Kind::Other);
    assert_eq!(d.signature.as_ref().unwrap().params.len(), 2);
}
