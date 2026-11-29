//! JSON core: counts, ordering and type parameters of the API dump.

use crate::common::*;
use serde_json::json;
use super_ast::dart::parser::adapt;
use super_ast::model::*;

#[test]
fn core_counts_and_order() {
    let s = adapt(CORE).unwrap();
    assert_eq!(s.language, "dart");
    assert_eq!(s.package, "testcontainers_core");
    let n = |k: Kind| s.symbols.iter().filter(|x| x.kind == k).count();
    assert_eq!(n(Kind::Package), 1);
    assert_eq!(n(Kind::Class), 42);
    assert_eq!(n(Kind::Enum), 1);
    assert_eq!(n(Kind::TypeAlias), 2);
    assert_eq!(n(Kind::Function), 19);
    assert!(s.symbols.windows(2).all(|w| w[0].id < w[1].id));
    assert_eq!(adapt(CORE).unwrap(), s);
    assert!(s.unresolved.is_empty());
}

#[test]
fn core_method_type_param_is_type_param() {
    let s = adapt(CORE).unwrap();
    let m = get(
        &s,
        "package:testcontainers_core/testcontainers_core.dart#DockerContainer.use",
    );
    assert_eq!(m.type_params[0].name, "T");
    let ret = m.signature.as_ref().unwrap().returns.as_ref().unwrap();
    assert_eq!(ret.text, "Future<T>");
    assert_eq!(ret.args[0].origin, Origin::TypeParam);
    assert_eq!(ret.args[0].target, None);
}

#[test]
fn core_static_const_and_toplevel() {
    let s = adapt(CORE).unwrap();
    let c = s
        .symbols
        .iter()
        .find(|x| x.name == "continueStatuses")
        .unwrap();
    assert_eq!(c.kind, Kind::Constant);
    assert_eq!(c.value.as_deref(), Some("{'created', 'restarting'}"));
    let g = get(
        &s,
        "package:testcontainers_core/testcontainers_core.dart#labelLang",
    );
    assert_eq!(g.kind, Kind::Property);
    assert_eq!(g.ext["topLevelVariable"], json!(true));
    let t = s
        .symbols
        .iter()
        .find(|x| x.kind == Kind::TypeAlias && x.name == "DockerAuthInfo")
        .unwrap();
    assert!(t.ty.as_ref().unwrap().text.starts_with("({String password"));
}
