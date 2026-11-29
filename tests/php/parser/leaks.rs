//! The leak demo: internal, external and interface types stay visible.

use super::*;
use serde_json::json;

#[test]
fn leak_demo_internal_external_and_interface_are_visible() {
    let s = adapt(LEAK).unwrap();
    let lib = "Demo\\Lib";
    let internals = get(&s, &format!("{lib}\\Internals"));
    assert!(internals.internal);
    let peek = get(&s, &format!("{lib}\\Client::peek()"));
    assert_eq!(peek.visibility, Visibility::Public);
    let r = peek.signature.as_ref().unwrap().returns.as_ref().unwrap();
    assert_eq!(
        (r.origin, r.target.as_deref()),
        (Origin::Internal, Some(internals.id.as_str()))
    );
    let headers = get(&s, &format!("{lib}\\Client::headers()"));
    let hr = headers
        .signature
        .as_ref()
        .unwrap()
        .returns
        .as_ref()
        .unwrap();
    assert_eq!(hr.text, "Dep\\Headers");
    assert_eq!((hr.origin, hr.target.as_deref()), (Origin::External, None));
    let transport = get(&s, &format!("{lib}\\Transport"));
    assert_eq!(transport.kind, Kind::Interface);
    let ctor = get(&s, &format!("{lib}\\Client::__construct()"));
    let p = &ctor.signature.as_ref().unwrap().params[0];
    let pt = p.ty.as_ref().unwrap();
    assert_eq!(
        (pt.origin, pt.target.as_deref()),
        (Origin::Internal, Some(transport.id.as_str()))
    );
    assert_eq!(
        get(&s, &format!("{lib}\\Client::reset()")).visibility,
        Visibility::Protected
    );
    assert_eq!(
        get(&s, &format!("{lib}\\Client::trace()")).visibility,
        Visibility::Private
    );
}

#[test]
fn leak_demo_fully_qualified_names_are_not_own_namespace() {
    let input = json!({
        "classes": [
            {"name": "Demo\\Lib\\Client", "kind": "class", "properties": [
                {"name": "dep", "visibility": "public", "type": {"type": "\\Dep\\Headers"}},
                {"name": "own", "visibility": "public", "type": {"type": "\\Demo\\Lib\\Internals"}}
            ]},
            {"name": "Demo\\Lib\\Internals", "kind": "class"}
        ]
    });
    let s = adapt(&input.to_string()).unwrap();
    let dep = get(&s, "Demo\\Lib\\Client::$dep").ty.clone().unwrap();
    assert_eq!((dep.origin, dep.target), (Origin::External, None));
    let own = get(&s, "Demo\\Lib\\Client::$own").ty.clone().unwrap();
    assert_eq!(
        (own.origin, own.target.as_deref()),
        (Origin::Internal, Some("Demo\\Lib\\Internals"))
    );
}
