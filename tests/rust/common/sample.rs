//! Shared fixtures and helpers for the Rust adapter and rule tests.

use serde_json::{Value, json};
use super_ast::model::{Snapshot, Symbol, TypeRef};
use super_ast::rust::adapt;

pub const SAMPLE: &str = include_str!("../../fixtures/rust/samples/sample_api.json");

pub fn snap() -> Snapshot {
    adapt(SAMPLE).expect("sample adapts")
}

pub fn get<'a>(s: &'a Snapshot, id: &str) -> &'a Symbol {
    s.symbols
        .iter()
        .find(|x| x.id == id)
        .unwrap_or_else(|| panic!("missing symbol {id}"))
}

/// Every type reference of a symbol, nested type arguments included.
pub fn all_refs(s: &Symbol) -> Vec<&TypeRef> {
    let mut roots: Vec<&TypeRef> = s.ty.iter().collect();
    roots.extend(
        s.type_params
            .iter()
            .flat_map(|p| p.bounds.iter().chain(p.default.iter())),
    );
    roots.extend(s.supertypes.iter().map(|x| &x.ty));
    if let Some(sig) = &s.signature {
        roots.extend(sig.params.iter().filter_map(|p| p.ty.as_ref()));
        roots.extend(sig.returns.iter());
    }
    let mut out = vec![];
    while let Some(t) = roots.pop() {
        out.push(t);
        roots.extend(t.args.iter());
    }
    out
}

pub fn find_path_id(v: &Value, path: &str) -> Option<u64> {
    match v {
        Value::Object(o) => o
            .get("resolved_path")
            .filter(|r| r["path"] == json!(path))
            .and_then(|r| r["id"].as_u64())
            .or_else(|| o.values().find_map(|x| find_path_id(x, path))),
        Value::Array(a) => a.iter().find_map(|x| find_path_id(x, path)),
        _ => None,
    }
}

pub fn rename_path(v: &mut Value, id: u64, path: &str) {
    match v {
        Value::Object(o) => {
            if let Some(r) = o.get_mut("resolved_path")
                && r["id"].as_u64() == Some(id)
            {
                r["path"] = json!(path);
            }
            o.values_mut().for_each(|x| rename_path(x, id, path));
        }
        Value::Array(a) => a.iter_mut().for_each(|x| rename_path(x, id, path)),
        _ => {}
    }
}
