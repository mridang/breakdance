//! json parser tests: generic_parameter_references_are_type_param, local_type_missing_from_paths_is_internal_without_target, unknown_type_missing_everywhere_stays_unknown and others.

use crate::common::*;
use super_ast::model::{Kind, Origin, Visibility};
use super_ast::rust::adapt;

#[test]
fn generic_parameter_references_are_type_param() {
    let s = snap();
    let mut seen = 0;
    for sym in &s.symbols {
        for t in all_refs(sym) {
            if matches!(t.text.as_str(), "T" | "U") {
                seen += 1;
                assert_eq!(t.origin, Origin::TypeParam, "{} in {}", t.text, sym.id);
                assert_eq!(t.target, None);
            }
        }
    }
    assert!(seen >= 5, "only {seen} parameter references");
    let alias = get(&s, "sample_api::Alias");
    assert_eq!(alias.ty.as_ref().unwrap().args[0].origin, Origin::TypeParam);
}

#[test]
fn local_type_missing_from_paths_is_internal_without_target() {
    for (also_index, written) in [(false, None), (true, Some("crate::private::Hidden"))] {
        let s = hidden_without_paths(also_index, written);
        let ret = get(&s, "sample_api::leaks")
            .signature
            .as_ref()
            .unwrap()
            .returns
            .clone()
            .unwrap();
        assert_eq!((ret.origin, ret.target), (Origin::Internal, None));
    }
}

#[test]
fn unknown_type_missing_everywhere_stays_unknown() {
    let s = hidden_without_paths(true, None);
    let ret = get(&s, "sample_api::leaks")
        .signature
        .as_ref()
        .unwrap()
        .returns
        .clone()
        .unwrap();
    assert_eq!((ret.origin, ret.target), (Origin::Unknown, None));
}

#[test]
fn leak_demo_pub_crate_type_is_kept_and_reached_by_peek() {
    let s = adapt(LEAK).unwrap();
    let internals = get(&s, "demo_lib::Internals");
    assert_eq!(internals.kind, Kind::Struct);
    assert_eq!(internals.visibility, Visibility::Internal);
    let r = leak_return(&s, "demo_lib::Client::peek");
    assert_eq!(
        (r.origin, r.target.as_deref()),
        (Origin::Internal, Some("demo_lib::Internals"))
    );
}

#[test]
fn leak_demo_dependency_type_is_external() {
    let s = adapt(LEAK).unwrap();
    let r = leak_return(&s, "demo_lib::Client::headers");
    assert_eq!(r.text, "dep::Headers");
    assert_eq!(r.origin, Origin::External);
    assert_eq!(
        get(&s, "demo_lib::Client::fetch").visibility,
        Visibility::Public
    );
}
