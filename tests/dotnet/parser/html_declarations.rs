//! Parser tests for the .NET adapter.

use crate::common::parser::*;
use super_ast::dotnet::parser::adapt_many;
use super_ast::model::*;

#[test]
fn errors_and_empty_inputs() {
    assert!(adapt_many(&[]).is_err());
    assert!(adapt_many(&["not json"]).is_err());
    assert!(adapt_many(&[r#"{"type":"namespace","uid":"A"}"#]).is_err());
}

#[test]
fn html_enum_cases_have_no_values_and_say_so() {
    let body = r#"<h3 id="fields">Fields</h3>
<table><thead><tr><th>Name</th><th>Description</th></tr></thead><tbody>
<tr><td id="Lib_Color_Red">Red</td><td></td></tr>
<tr><td id="Lib_Color_Green">Green</td><td></td></tr>
</tbody></table>"#;
    let page = type_page("Enum", "Color", "Lib.Color", "public enum Color", body);
    let s = html_snapshot(&[&page]);
    let red = get(&s, "Lib.Color#Red");
    assert_eq!(red.kind, Kind::EnumCase);
    assert_eq!(red.value, None);
    assert_eq!(
        red.ext.get("value_unrendered"),
        Some(&serde_json::json!(true))
    );
    assert!(
        s.unresolved
            .iter()
            .any(|u| u.reason.contains("enum member values are not rendered"))
    );
}

#[test]
fn html_delegate_invoke_signature_is_read_from_the_declaration() {
    let body = r#"<h5 class="parameters">Parameters</h5>
<table><tbody><tr><td><a class="xref" href="https://learn.microsoft.com/dotnet/api/system.eventargs">EventArgs</a></td><td><span class="parametername">e</span></td><td></td></tr></tbody></table>"#;
    let page = type_page(
        "Delegate",
        "Handler",
        "Lib.Handler",
        "public delegate void Handler(object sender, EventArgs e)",
        body,
    );
    let s = html_snapshot(&[&page]);
    let h = get(&s, "Lib.Handler");
    assert_eq!(h.ext.get("delegate"), Some(&serde_json::json!(true)));
    let sig = h.signature.as_ref().unwrap();
    assert_eq!(sig.params.len(), 2);
    assert_eq!(sig.params[0].ty.as_ref().unwrap().origin, Origin::Builtin);
    assert_eq!(sig.params[1].ty.as_ref().unwrap().text, "System.EventArgs");
    assert_eq!(sig.params[1].ty.as_ref().unwrap().origin, Origin::Builtin);
    assert!(sig.returns.is_none());
}

#[test]
fn html_nested_type_takes_its_parent_from_the_uid() {
    let outer = type_page("Class", "Outer", "Lib.Outer", "public class Outer", "");
    let inner = type_page(
        "Class",
        "Outer.Inner",
        "Lib.Outer.Inner",
        "public class Outer.Inner",
        "",
    );
    let s = html_snapshot(&[&outer, &inner]);
    assert_eq!(
        get(&s, "Lib.Outer.Inner").parent.as_deref(),
        Some("Lib.Outer")
    );
    assert_eq!(get(&s, "Lib.Outer").parent, None);
}
