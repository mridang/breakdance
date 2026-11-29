//! json parser tests: methods_with_where_and_deprecation.

use crate::common::*;
use serde_json::{Value, json};
use super_ast::model::Kind;
use super_ast::rust::adapt;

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

fn trait_doc(bounds: Value, preds: Value) -> String {
    let item = |id: u64, name: &str, inner: Value| json!({"id": id, "crate_id": 0, "name": name, "visibility": "public", "attrs": [], "inner": inner});
    let module = json!({"module": {"is_crate": true, "items": [1], "is_stripped": false}});
    let generics = json!({"params": [], "where_predicates": preds});
    let co = json!({"trait": {"is_auto": false, "is_unsafe": false, "items": [], "implementations": [],
        "is_dyn_compatible": true, "generics": generics, "bounds": bounds}});
    json!({
        "format_version": 61, "root": 0,
        "index": {"0": item(0, "demo", module), "1": item(1, "Co", co)},
        "paths": {"0": {"crate_id": 0, "path": ["demo"], "kind": "module"},
            "1": {"crate_id": 0, "path": ["demo", "Co"], "kind": "trait"},
            "2": {"crate_id": 1, "path": ["base", "Base"], "kind": "trait"}},
        "external_crates": {"1": {"name": "base"}}
    })
    .to_string()
}

#[test]
fn where_self_bound_reads_as_a_supertrait() {
    let args = json!({"angle_bracketed": {"args": [], "constraints": [
        {"name": "Assoc", "args": null, "binding": {"equality": {"type": {"primitive": "u8"}}}}]}});
    let base = json!({"trait_bound": {"trait": {"path": "Base", "id": 2, "args": args},
        "generic_params": [], "modifier": "none"}});
    let wh = json!([{"bound_predicate": {"type": {"generic": "Self"}, "bounds": [base.clone()],
        "generic_params": []}}]);
    let colon = adapt(&trait_doc(json!([base]), json!([]))).unwrap();
    let wh = adapt(&trait_doc(json!([]), wh)).unwrap();
    let texts = |s: &super_ast::model::Snapshot| -> Vec<String> {
        get(s, "demo::Co")
            .supertypes
            .iter()
            .map(|x| x.ty.text.clone())
            .collect()
    };
    assert_eq!(texts(&colon), ["Base<Assoc = u8>"]);
    assert_eq!(texts(&wh), texts(&colon));
}
