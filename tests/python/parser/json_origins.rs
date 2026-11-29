//! Where each type comes from: the own package, foreign packages, the standard library and type variables.

use crate::common::*;
use serde_json::Value;
use super_ast::model::*;
use super_ast::python::parser::adapt;

#[test]
fn sample_has_no_external_types_from_own_package() {
    let s = snap();
    let mut seen = Vec::new();
    for sym in &s.symbols {
        let refs = sym
            .ty
            .iter()
            .chain(sym.supertypes.iter().map(|x| &x.ty))
            .chain(
                sym.signature
                    .iter()
                    .flat_map(|sig| sig.params.iter().filter_map(|p| p.ty.as_ref())),
            )
            .chain(sym.signature.iter().filter_map(|sig| sig.returns.as_ref()));
        for t in refs {
            origins(t, &mut seen);
        }
    }
    assert!(seen.contains(&Origin::Internal));
    assert!(!seen.contains(&Origin::External));
}

#[test]
fn own_package_types_missing_from_dump_are_internal() {
    let json = r#"{"pkg":{"kind":"module","name":"pkg","exports":null,
            "imports":{"Gone":"pkg.gone.Gone"},"members":{
            "Here":{"kind":"class","name":"Here","bases":[],"decorators":[],"members":{}},
            "Alias":{"kind":"alias","name":"Alias","target_path":"pkg.lost.Lost"},
            "make":{"kind":"function","name":"make","returns":null,"decorators":[],"parameters":[
                {"name":"a","kind":"positional or keyword","default":null,"annotation":{"cls":"ExprName","name":"Gone"}},
                {"name":"b","kind":"positional or keyword","default":null,"annotation":"pkg.lost.Lost"},
                {"name":"c","kind":"positional or keyword","default":null,"annotation":{"cls":"ExprName","name":"Here"}}]}}}}"#;
    let s = adapt(json).unwrap();
    let params = &get(&s, "pkg.make").signature.as_ref().unwrap().params;
    for p in &params[..2] {
        let t = p.ty.as_ref().unwrap();
        assert_eq!(
            (t.origin, t.target.as_deref()),
            (Origin::Internal, None),
            "{}",
            t.text
        );
    }
    let here = params[2].ty.as_ref().unwrap();
    assert_eq!(
        (here.origin, here.target.as_deref()),
        (Origin::Internal, Some("pkg.Here"))
    );
    assert_eq!(
        get(&s, "pkg.Alias").ext["target_origin"],
        Value::from("internal")
    );
}

#[test]
fn foreign_and_stdlib_types_keep_their_origin() {
    let json = r#"{"pkg":{"kind":"module","name":"pkg","exports":null,
            "imports":{"Session":"requests.sessions.Session","Mapping":"typing.Mapping"},"members":{
            "make":{"kind":"function","name":"make","returns":null,"decorators":[],"parameters":[
                {"name":"a","kind":"positional or keyword","default":null,"annotation":{"cls":"ExprName","name":"Session"}},
                {"name":"b","kind":"positional or keyword","default":null,"annotation":{"cls":"ExprName","name":"Mapping"}},
                {"name":"c","kind":"positional or keyword","default":null,"annotation":"os.PathLike"}]}}}}"#;
    let s = adapt(json).unwrap();
    let params = &get(&s, "pkg.make").signature.as_ref().unwrap().params;
    let origin = |i: usize| params[i].ty.as_ref().unwrap().origin;
    assert_eq!(origin(0), Origin::External);
    assert_eq!(origin(1), Origin::Builtin);
    assert_eq!(origin(2), Origin::Builtin);
}
