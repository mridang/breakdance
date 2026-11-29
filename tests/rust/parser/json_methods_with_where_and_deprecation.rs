//! json parser tests: methods_with_where_and_deprecation.

use crate::common::*;
use serde_json::json;
use super_ast::model::Kind;

#[test]
fn methods_with_where_and_deprecation() {
    let s = snap();
    let old = get(&s, "sample_api::shapes::Point::old");
    assert_eq!(old.kind, Kind::Method);
    assert_eq!(old.parent.as_deref(), Some("sample_api::shapes::Point"));
    assert_eq!(old.type_params.len(), 1);
    let bounds: Vec<&str> = old.type_params[0]
        .bounds
        .iter()
        .map(|b| b.text.as_str())
        .collect();
    assert_eq!(bounds, ["Clone", "Default"]);
    let sig = old.signature.as_ref().unwrap();
    assert_eq!(sig.params.len(), 1);
    assert_eq!(sig.params[0].name, "_u");
    assert_eq!(sig.params[0].ty.as_ref().unwrap().text, "U");
    assert_eq!(sig.returns.as_ref().unwrap().text, "U");
    assert_eq!(
        old.ext["self_receiver"],
        json!({"kind": "ref", "text": "&self"})
    );
    assert_eq!(old.ext["impl_generics"], json!("<T: Copy>"));
    assert_eq!(old.ext["impl_for"], json!("Point<T>"));
    let d = old.deprecated.as_ref().unwrap();
    assert_eq!(d.since.as_deref(), Some("0.1.0"));
    assert_eq!(d.message.as_deref(), Some("use new"));
    assert!(!d.for_removal);

    let fetch = get(&s, "sample_api::shapes::Point::fetch");
    assert_eq!(fetch.modifiers, ["async"]);
    assert_eq!(fetch.ext["self_receiver"]["kind"], json!("ref_mut"));
    assert_eq!(
        fetch
            .signature
            .as_ref()
            .unwrap()
            .returns
            .as_ref()
            .unwrap()
            .text,
        "Result<(), String>"
    );
    assert_eq!(
        get(&s, "sample_api::shapes::Point::raw").modifiers,
        ["unsafe"]
    );
    let new = get(&s, "sample_api::shapes::Point::new");
    assert_eq!(new.kind, Kind::Function);
    assert!(!new.ext.contains_key("self_receiver"));
    let c = get(&s, "sample_api::shapes::Point::ORIGIN_NAME");
    assert_eq!(c.kind, Kind::Constant);
    assert_eq!(c.value.as_deref(), Some("\"o\""));
}
