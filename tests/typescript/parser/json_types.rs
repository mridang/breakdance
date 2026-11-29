//! TypeScript parser tests: json types.

use crate::common::*;
use super_ast::model::*;
use super_ast::typescript::parser::adapt;

#[test]
fn types_values_internal_and_reexports() {
    let s = adapt(PROBE).unwrap();
    let ty = |id: &str| sym(&s, id).ty.as_ref().unwrap().text.clone();
    assert_eq!(ty("U"), "\"a\" | \"b\" | number");
    assert_eq!(sym(&s, "U").ty.as_ref().unwrap().args.len(), 3);
    assert_eq!(ty("Cond"), "T extends string ? \"S\" : never");
    assert_eq!(ty("Mapped"), "{ readonly [K in keyof T]?: T[K] }");
    assert_eq!(ty("Tpl"), "`x-${string}`");
    assert_eq!(ty("inferred"), "{ a: number; b: number[] }");
    let f = sym(&s, "f(T,number,string)");
    assert_eq!(f.type_params[0].bounds[0].text, "object");
    assert_eq!(
        f.signature.as_ref().unwrap().returns.as_ref().unwrap().text,
        "asserts a is T"
    );
    assert_eq!(
        f.signature.as_ref().unwrap().params[1].default.as_deref(),
        Some("3")
    );
    assert_eq!(sym(&s, "E.B").value.as_deref(), Some("\"b\""));
    assert_eq!(sym(&s, "CE").modifiers, ["const"]);
    assert_eq!(sym(&s, "k").kind, Kind::Constant);
    assert_eq!(sym(&s, "inferred").kind, Kind::Variable);
    assert_eq!(sym(&s, "inferred").ext["value_elided"], true);
    assert!(sym(&s, "hidden()").internal);
    assert_eq!(sym(&s, "hidden()").annotations, ["@internal"]);
    let r = sym(&s, "Renamed");
    assert_eq!(
        (r.kind, r.ext["reexport_of"].as_str()),
        (Kind::Class, Some("Impl"))
    );
    assert!(r.deprecated.is_some());
    assert_eq!(sym(&s, "ns.Impl").ext["reexport_of"], "Impl");
    assert_eq!(sym(&s, "NS.z").parent.as_deref(), Some("NS"));
}

#[test]
fn type_parameters_in_scope_are_type_param_origin() {
    let s = adapt(PROBE).unwrap();
    let p = sym(&s, "Base#run(T)");
    let t = p.signature.as_ref().unwrap().params[0].ty.as_ref().unwrap();
    assert_eq!(
        (t.text.as_str(), t.origin, t.target.as_deref()),
        ("T", Origin::TypeParam, None)
    );
    let f = sym(&s, "f(T,number,string)");
    let ft = f.signature.as_ref().unwrap().params[0].ty.as_ref().unwrap();
    assert_eq!(ft.origin, Origin::TypeParam);
    let k = sym(&s, "Opts#b").ty.as_ref().unwrap();
    assert_eq!((k.text.as_str(), k.origin), ("K", Origin::TypeParam));
}
