//! Checks the leaked and hidden types that the pkg.go.dev HTML reading keeps visible.

use crate::common::*;
use breakdance::model::*;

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
