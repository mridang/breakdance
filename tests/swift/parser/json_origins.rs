//! Parser-level Swift tests: symbol-graph and DocC HTML inputs through the public adapter entry points.

use crate::common::*;
use super_ast::model::*;
use super_ast::swift::parser::{adapt, adapt_many};

#[test]
fn sibling_module_refs_are_not_external_when_analysed_together() {
    let single = adapt(COMPOSE).unwrap();
    assert!(all_type_refs(&single).iter().any(|t| {
        t.text == "TestcontainersCore.WaitStrategyTarget" && t.origin == Origin::External
    }));
    let both = adapt_many(&[COMPOSE, CORE]).unwrap();
    let refs = all_type_refs(&both);
    assert!(refs.iter().all(|t| t.origin != Origin::External));
    let wait = refs
        .iter()
        .find(|t| t.text == "TestcontainersCore.WaitStrategyTarget")
        .unwrap();
    assert_eq!(
        (wait.origin, wait.target.as_deref()),
        (Origin::Internal, None)
    );
    let conn = refs.iter().find(|t| t.text == "ConnectionMode?").unwrap();
    assert_eq!(
        conn.target.as_deref(),
        Some("TestcontainersCore.ConnectionMode")
    );
}

#[test]
fn leak_demo_internal_by_convention_type_is_exposed() {
    let s = adapt(LEAKDEMO).unwrap();
    assert_eq!(s.package, "DemoLib");
    let internals = find(&s, "DemoLib._Internals");
    assert_eq!(internals.visibility, Visibility::Public);
    assert!(internals.internal);
    let ret = find(&s, "DemoLib.Client.peek()")
        .signature
        .as_ref()
        .unwrap()
        .returns
        .clone()
        .unwrap();
    assert_eq!(
        (ret.text.as_str(), ret.origin, ret.target.as_deref()),
        ("_Internals", Origin::Internal, Some("DemoLib._Internals"))
    );
}

#[test]
fn leak_demo_dependency_type_is_external() {
    let s = adapt(LEAKDEMO).unwrap();
    let ret = find(&s, "DemoLib.Client.headers()")
        .signature
        .as_ref()
        .unwrap()
        .returns
        .clone()
        .unwrap();
    assert_eq!(
        (ret.text.as_str(), ret.origin, ret.target.clone()),
        ("Headers", Origin::External, None)
    );
    assert!(s.symbols.iter().all(|x| !x.id.contains("Headers")));
}

#[test]
fn leak_demo_transport_is_exposed() {
    let s = adapt(LEAKDEMO).unwrap();
    assert_eq!(find(&s, "DemoLib.Transport").kind, Kind::Protocol);
    let init = find(&s, "DemoLib.Client.init(transport:)");
    let param = &init.signature.as_ref().unwrap().params[0];
    let ty = param.ty.as_ref().unwrap();
    assert_eq!(
        (ty.origin, ty.target.as_deref()),
        (Origin::Internal, Some("DemoLib.Transport"))
    );
}

#[test]
fn leak_demo_internal_level_symbols_are_kept() {
    let s = adapt(LEAKDEMO).unwrap();
    assert_eq!(find(&s, "DemoLib.Cache").visibility, Visibility::Internal);
    assert_eq!(find(&s, "DemoLib.Response").visibility, Visibility::Public);
}
