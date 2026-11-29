//! Convert tests for the type origins the converter assigns: type parameters, builtins and foreign absolute names.

use crate::common::sym;
use super_ast::model::*;
use super_ast::ruby::parser::adapt;

#[test]
fn type_parameters_in_scope_are_type_param_origin() {
    let j = r#"{"format_version":1,"yard":[],"rbs":[{"kind":"class","name":"Box","file":"sig/box.rbs","type_params":["out T"],"members":[
      {"member":"method","name":"get","kind":"instance","visibility":"public","overloads":["() -> T"]},
      {"member":"method","name":"pair","kind":"instance","visibility":"public","overloads":["[U < Array[T]] (U u, T t) -> Array[T | nil]"]},
      {"member":"method","name":"wrap","kind":"instance","visibility":"public","overloads":["[Elem] (Elem e) -> Box[Elem]"]}]}]}"#;
    let a = adapt(j).unwrap();
    let ret = |m: &str| {
        sym(&a, m)
            .signature
            .as_ref()
            .unwrap()
            .returns
            .clone()
            .unwrap()
    };
    let g = ret("Box#get");
    assert_eq!((g.origin, g.target), (Origin::TypeParam, None));
    let p = sym(&a, "Box#pair");
    let ps = &p.signature.as_ref().unwrap().params;
    assert_eq!(ps[0].ty.as_ref().unwrap().origin, Origin::TypeParam);
    assert_eq!(ps[1].ty.as_ref().unwrap().origin, Origin::TypeParam);
    assert_eq!(p.type_params[0].bounds[0].args[0].origin, Origin::TypeParam);
    let r = ret("Box#pair");
    assert_eq!(r.origin, Origin::Builtin);
    assert_eq!(r.args[0].origin, Origin::TypeParam);
    let w = ret("Box#wrap");
    assert_eq!(w.args[0].origin, Origin::TypeParam);
    assert_eq!(w.target.as_deref(), Some("Box"));
}

#[test]
fn builtin_and_absolute_foreign_types_are_not_internal() {
    let j = r#"{"format_version":1,"yard":[],"rbs":[{"kind":"class","name":"Acme::Client","file":"sig/client.rbs","type_params":[],"members":[
      {"member":"method","name":"run","kind":"instance","visibility":"public","overloads":["(String s, Array[Integer] a, ::Faraday::Error e) -> bool"]}]}]}"#;
    let a = adapt(j).unwrap();
    let ps = &sym(&a, "Acme::Client#run")
        .signature
        .as_ref()
        .unwrap()
        .params;
    assert_eq!(ps[0].ty.as_ref().unwrap().origin, Origin::Builtin);
    let arr = ps[1].ty.as_ref().unwrap();
    assert_eq!(
        (arr.origin, arr.args[0].origin),
        (Origin::Builtin, Origin::Builtin)
    );
    let foreign = ps[2].ty.as_ref().unwrap();
    assert_eq!(
        (foreign.origin, foreign.target.as_deref()),
        (Origin::External, None)
    );
    let ret = sym(&a, "Acme::Client#run")
        .signature
        .as_ref()
        .unwrap()
        .returns
        .clone()
        .unwrap();
    assert_eq!(ret.origin, Origin::Builtin);
}
