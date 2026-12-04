//! Unit tests for `split`, kept beside the code they check.

use super::*;
use crate::model::Kind;
use serde_json::json;

fn shared() -> Shared {
    Shared {
        path: "demo::T".into(),
        name: "T".into(),
        labels: vec!["auto".into()],
        docs: Some("d".into()),
    }
}

fn symbol() -> Symbol {
    let mut s = Symbol::new("demo::T", Kind::Trait, "T");
    s.visibility = Visibility::Public;
    s.annotations = vec!["non_exhaustive".into(), "must_use".into()];
    s.ext.insert("portability".into(), json!("Unix"));
    s.ext.insert("has_stripped_fields".into(), json!(true));
    s.ext.insert("stripped_positions".into(), json!([1, 2]));
    s.ext.insert("dyn_compatible".into(), json!(false));
    s.ext.insert("crate_version".into(), json!("1.0"));
    s.ext.insert("struct_kind".into(), json!("unit"));
    s
}

#[test]
fn typed_fields_leave_the_extras_of_the_symbol() {
    let sig = RustSig::of_symbol(symbol());
    assert_eq!(sig.attributes[0], Attribute::NonExhaustive);
    assert_eq!(sig.portability.as_deref(), Some("Unix"));
    assert_eq!(sig.stripped.positions, vec![1, 2]);
    assert_eq!(sig.dyn_compatible, Some(false));
    let keys: Vec<_> = sig.rest.as_ref().unwrap().ext.keys().collect();
    assert_eq!(keys, ["struct_kind"]);
}

#[test]
fn a_symbol_survives_a_round_trip_through_its_signature() {
    let mut want = symbol();
    want.modifiers = vec!["auto".into()];
    want.docs = Some("d".into());
    let got = RustSig::of_symbol(symbol()).into_symbol(shared()).unwrap();
    assert_eq!(got, want);
}
