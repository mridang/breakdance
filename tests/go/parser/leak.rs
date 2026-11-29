//! Checks that JSON fields without a model slot are kept and that leaked hidden types stay visible.

use crate::common::*;
use super_ast::go::parser::adapt;
use super_ast::model::*;

#[test]
fn json_fields_without_a_slot_are_kept_in_ext() {
    let s = adapt(include_str!("../../fixtures/go/samples/leakdemo.json")).unwrap();
    let t = s.symbols.iter().find(|x| x.kind == Kind::Struct).unwrap();
    assert_eq!(t.ext["kind"], "struct");
    assert!(t.ext.contains_key("visibility"));
}

#[test]
fn leak_demo_hidden_types_are_visible() {
    let s = adapt(LEAK).unwrap();
    let lib = "example.com/lib";
    let st = find(&s, &format!("{lib}.state"));
    assert_eq!(st.visibility, Visibility::Private);
    let peek = find(&s, &format!("{lib}.Client.Peek"));
    assert_eq!(peek.visibility, Visibility::Public);
    let r = peek.signature.as_ref().unwrap().returns.as_ref().unwrap();
    assert_eq!(r.text, format!("*{lib}.state"));
    assert_eq!(
        (r.origin, r.target.as_deref()),
        (Origin::Internal, Some(&*format!("{lib}.state")))
    );
    let store = find(&s, &format!("{lib}/internal/store.Store"));
    assert_eq!(store.visibility, Visibility::Internal);
    assert_eq!(
        find(&s, &format!("{lib}/internal/store")).visibility,
        Visibility::Internal
    );
    let sr = find(&s, &format!("{lib}.Client.Store"))
        .signature
        .as_ref()
        .unwrap()
        .returns
        .as_ref()
        .unwrap();
    assert_eq!(sr.target.as_deref(), Some(&*store.id));
    let h = find(&s, &format!("{lib}.Client.Headers"));
    let hr = h.signature.as_ref().unwrap().returns.as_ref().unwrap();
    assert_eq!(hr.text, "example.com/dep.Headers");
    assert_eq!((hr.origin, hr.target.as_deref()), (Origin::External, None));
    let t = find(&s, &format!("{lib}.Transport"));
    assert_eq!(
        (t.kind, t.visibility),
        (Kind::Interface, Visibility::Public)
    );
    let f = find(&s, &format!("{lib}.Client.Fetch"));
    assert_eq!(f.visibility, Visibility::Public);
}
