//! Checks that the pkg.go.dev HTML reading agrees with the JSON dump of the same package.

use crate::common::*;
use super_ast::go::parser::adapt;
use super_ast::model::*;

#[test]
fn html_exported_api_matches_the_json_dump() {
    let (h, j) = (html_snap(), adapt(LEAK).unwrap());
    assert_eq!(h.package, j.package);
    assert!(h.source.tool.starts_with("godoc-html"));
    for sym in &h.symbols {
        let other = j
            .symbols
            .iter()
            .find(|x| x.id == sym.id)
            .unwrap_or_else(|| panic!("json lacks {}", sym.id));
        assert_eq!(
            (sym.kind, sym.visibility),
            (other.kind, other.visibility),
            "{}",
            sym.id
        );
        assert_eq!(sym.parent, other.parent, "{}", sym.id);
        if !sym.id.ends_with(".Peek") {
            assert_eq!(sym.signature, other.signature, "{}", sym.id);
        }
    }
    let json_ids: Vec<&str> = j
        .symbols
        .iter()
        .filter(|s| s.visibility != Visibility::Private)
        .map(|s| s.id.as_str())
        .collect();
    for id in json_ids {
        assert!(h.symbols.iter().any(|s| s.id == id), "html lacks {id}");
    }
}

#[test]
fn html_leaks_survive() {
    let s = html_snap();
    let ret = |id: &str| {
        find(&s, id)
            .signature
            .as_ref()
            .unwrap()
            .returns
            .clone()
            .unwrap()
    };
    let peek = ret(&format!("{LIB}.Client.Peek"));
    assert_eq!(peek.text, format!("*{LIB}.state"));
    assert_eq!((peek.origin, peek.target), (Origin::Internal, None));
    assert!(s.symbols.iter().all(|x| x.name != "state"));
    let h = ret(&format!("{LIB}.Client.Headers"));
    assert_eq!(h.text, "example.com/dep.Headers");
    assert_eq!((h.origin, h.target), (Origin::External, None));
    let st = ret(&format!("{LIB}.Client.Store"));
    let store_id = format!("{LIB}/internal/store.Store");
    assert_eq!(st.target.as_deref(), Some(store_id.as_str()));
    assert_eq!(find(&s, &store_id).visibility, Visibility::Internal);
    assert_eq!(find(&s, &format!("{LIB}.Transport")).kind, Kind::Interface);
}
