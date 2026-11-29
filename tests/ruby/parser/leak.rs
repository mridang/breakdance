//! Leak-demo tests: an API-private type stays internal, a dependency type is external, and raw fields are kept.

use crate::common::{LEAK, sym};

use super_ast::model::*;
use super_ast::ruby::parser::adapt;

#[test]
fn leak_demo_api_private_type_is_internal() {
    let a = adapt(LEAK).unwrap();
    assert!(a.unresolved.is_empty(), "{:?}", a.unresolved);
    assert!(sym(&a, "DemoLib::Internals").internal);
    let peek = sym(&a, "DemoLib::Client#peek");
    assert_eq!(peek.visibility, Visibility::Public);
    let ret = peek.signature.as_ref().unwrap().returns.as_ref().unwrap();
    assert_eq!(
        (ret.origin, ret.target.as_deref()),
        (Origin::Internal, Some("DemoLib::Internals"))
    );
}

#[test]
fn leak_demo_absolute_dependency_type_is_external() {
    let a = adapt(LEAK).unwrap();
    let ret = sym(&a, "DemoLib::Client#headers")
        .signature
        .as_ref()
        .unwrap()
        .returns
        .clone()
        .unwrap();
    assert_eq!(ret.text, "::Dep::Headers");
    assert_eq!(
        (ret.origin, ret.target.as_deref()),
        (Origin::External, None)
    );
    assert!(a.symbols.iter().all(|s| !s.id.starts_with("Dep")));
}

#[test]
fn leak_demo_transport_is_exposed_through_initialize() {
    let a = adapt(LEAK).unwrap();
    assert_eq!(sym(&a, "DemoLib::Transport").kind, Kind::Mixin);
    let ctor = sym(&a, "DemoLib::Client#initialize");
    let p = &ctor.signature.as_ref().unwrap().params[0];
    assert_eq!(
        p.ty.as_ref().unwrap().target.as_deref(),
        Some("DemoLib::Transport")
    );
}

#[test]
fn raw_input_fields_without_model_slot_are_kept_in_ext() {
    let a = adapt(LEAK).unwrap();
    let ns = sym(&a, "DemoLib::Internals");
    assert!(ns.ext.contains_key("kind") && ns.ext.contains_key("tags"));
    let secret = sym(&a, "DemoLib::Internals#secret");
    assert_eq!(secret.ext["dynamic"], true);
    assert_eq!(secret.ext["scope"], "instance");
    let peek = sym(&a, "DemoLib::Client#peek");
    assert_eq!(peek.ext["member"], "method");
    assert!(peek.ext["overloads"].is_string() || peek.ext["overloads"].is_array());
}
