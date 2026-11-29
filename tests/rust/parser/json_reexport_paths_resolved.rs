//! json parser tests: reexport_paths_resolved, non_exhaustive_repr_and_values, unreachable_and_hidden_items.

use crate::common::*;
use serde_json::json;
use super_ast::model::{Kind, Origin};

#[test]
fn reexport_paths_resolved() {
    let s = snap();
    assert!(
        s.symbols
            .iter()
            .all(|x| x.id != "sample_api::P" && x.id != "sample_api::Point")
    );
    let kind = get(&s, "sample_api::shapes::Kind");
    assert_eq!(kind.ext["reexported_as"], json!(["sample_api::Kind"]));
    assert_eq!(
        get(&s, "sample_api::shapes").parent.as_deref(),
        Some("sample_api")
    );
    assert_eq!(get(&s, "sample_api::from_macro").kind, Kind::Function);
    assert_eq!(get(&s, "sample_api::mk!").kind, Kind::Macro);
}

#[test]
fn non_exhaustive_repr_and_values() {
    let s = snap();
    let k = get(&s, "sample_api::shapes::Kind");
    assert!(k.modifiers.contains(&"non_exhaustive".to_string()));
    assert_eq!(k.annotations, ["non_exhaustive"]);
    assert_eq!(k.ext["variants"], json!(["A", "B", "C"]));
    assert_eq!(
        get(&s, "sample_api::shapes::Kind::B").ext["variant_kind"],
        json!("tuple")
    );
    let f = get(&s, "sample_api::shapes::Kind::C.v");
    assert_eq!(f.ty.as_ref().unwrap().text, "i32");
    let r = get(&s, "sample_api::Repr");
    assert_eq!(r.annotations, ["repr(u8)"]);
    assert_eq!(get(&s, "sample_api::Repr::X").value.as_deref(), Some("1"));
    assert_eq!(get(&s, "sample_api::Repr::Y").value.as_deref(), Some("2"));
    let max = get(&s, "sample_api::MAX");
    assert_eq!(max.value.as_deref(), Some("10u32"));
    assert_eq!(max.ty.as_ref().unwrap().text, "u32");
    let name = get(&s, "sample_api::NAME");
    assert_eq!(name.kind, Kind::Variable);
    assert_eq!(name.modifiers, ["static"]);
    assert_eq!(name.value.as_deref(), Some("\"n\""));
    let alias = get(&s, "sample_api::Alias");
    assert_eq!(alias.kind, Kind::TypeAlias);
    assert_eq!(alias.ty.as_ref().unwrap().text, "Vec<T>");
    assert_eq!(alias.ty.as_ref().unwrap().origin, Origin::Builtin);
    let u = get(&s, "sample_api::U");
    assert_eq!(u.kind, Kind::Union);
    assert_eq!(get(&s, "sample_api::U.b").ty.as_ref().unwrap().text, "f32");
}

#[test]
fn unreachable_and_hidden_items() {
    let s = snap();
    assert!(
        s.symbols
            .iter()
            .all(|x| !x.id.contains("hidden") && !x.id.contains("Hidden"))
    );
    assert!(s.symbols.iter().all(|x| !x.id.contains("extra_only")));
    assert!(
        s.unresolved
            .iter()
            .any(|u| u.reason.contains("`Hidden`") && u.reason.contains("not reachable"))
    );
    let leaks = get(&s, "sample_api::leaks");
    let ret = leaks.signature.as_ref().unwrap().returns.as_ref().unwrap();
    assert_eq!(ret.text, "private::Hidden");
    assert_eq!(ret.origin, Origin::Internal);
    assert_eq!(ret.target, None);
}
