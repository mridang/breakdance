//! Convert tests for types the dump lacks: an own-package name stays internal without a target.

use crate::common::sym;
use super_ast::model::*;
use super_ast::ruby::parser::adapt;

#[test]
fn own_package_types_missing_from_dump_are_internal_without_target() {
    let j = r#"{"format_version":1,"yard":[],"rbs":[{"kind":"class","name":"Acme::Api","file":"sig/api.rbs","superclass":"Acme::Base","type_params":[],"members":[
      {"member":"method","name":"send_it","kind":"instance","visibility":"public","overloads":["(Models::Req req, ::Acme::Missing m) -> Models::Res?"]},
      {"member":"method","name":"self_ref","kind":"instance","visibility":"public","overloads":["(Acme::Api other) -> Acme::Api"]}]}]}"#;
    let a = adapt(j).unwrap();
    let sup = &sym(&a, "Acme::Api").supertypes[0].ty;
    assert_eq!(
        (sup.origin, sup.target.as_deref()),
        (Origin::Internal, None)
    );
    let ps = &sym(&a, "Acme::Api#send_it")
        .signature
        .as_ref()
        .unwrap()
        .params;
    let req = ps[0].ty.as_ref().unwrap();
    assert_eq!(
        (req.origin, req.target.as_deref()),
        (Origin::Internal, None)
    );
    let missing = ps[1].ty.as_ref().unwrap();
    assert_eq!(
        (missing.origin, missing.target.as_deref()),
        (Origin::Internal, None)
    );
    let res = sym(&a, "Acme::Api#send_it")
        .signature
        .as_ref()
        .unwrap()
        .returns
        .clone()
        .unwrap();
    assert_eq!((res.origin, res.nullable), (Origin::Internal, Some(true)));
    let known = sym(&a, "Acme::Api#self_ref")
        .signature
        .as_ref()
        .unwrap()
        .returns
        .clone()
        .unwrap();
    assert_eq!(
        (known.origin, known.target.as_deref()),
        (Origin::Internal, Some("Acme::Api"))
    );
}
