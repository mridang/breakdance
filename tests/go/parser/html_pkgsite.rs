//! Checks the origins and visibility that the pkg.go.dev HTML reading assigns to types.

use crate::common::*;
use breakdance::model::*;

#[test]
fn real_pkgsite_origins_and_visibility() {
    let s = html_snap();
    let sig = |id: &str| find(&s, id).signature.clone().unwrap();
    let ret = |id: &str| sig(id).returns.unwrap();
    let hdr = find(&s, &format!("{LIB}.Client.Headers"));
    assert_eq!(hdr.visibility, Visibility::Public);
    let h = ret(&hdr.id);
    assert_eq!(
        (h.text.as_str(), h.origin),
        ("example.com/dep.Headers", Origin::External)
    );
    let st = ret(&format!("{LIB}.Client.Store"));
    assert_eq!(st.text, format!("*{LIB}/internal/store.Store"));
    assert_eq!(st.origin, Origin::Internal);
    let fetch = ret(&format!("{LIB}.Client.Fetch"));
    assert_eq!(fetch.text, format!("{LIB}.Response"));
    assert_eq!(fetch.origin, Origin::Internal);
    assert_eq!(
        find(&s, &format!("{LIB}.Client.Fetch")).visibility,
        Visibility::Public
    );
    assert_eq!(
        find(&s, &format!("{LIB}.Response.Status")).kind,
        Kind::Field
    );
}
