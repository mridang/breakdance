//! Checks module-path inference, internal visibility and deprecation read from JSON dumps.

use crate::common::*;
use super_ast::go::parser::adapt;
use super_ast::model::*;

#[test]
fn own_module_types_missing_from_dump_are_internal() {
    let json = r#"{"module":"ex.com/m","packages":[{"importPath":"ex.com/m/p","name":"p",
          "types":[{"name":"S","kind":"struct"}],
          "funcs":[{"name":"F","sig":{"typeParams":[{"name":"T","type":"~int | ~string"}],
            "params":[{"name":"a","type":"ex.com/m/q.Missing"},{"name":"b","type":"ex.com/m/p.S"},
                      {"name":"c","type":"T"},{"name":"d","type":"[]T"}],
            "results":[{"type":"github.com/x/y.Ext"}]}}]}]}"#;
    let s = adapt(json).unwrap();
    let f = find(&s, "ex.com/m/p.F");
    let sig = f.signature.as_ref().unwrap();
    let (a, b, c, d) = (
        &sig.params[0],
        &sig.params[1],
        &sig.params[2],
        &sig.params[3],
    );
    let a = a.ty.as_ref().unwrap();
    assert_eq!((a.origin, a.target.as_deref()), (Origin::Internal, None));
    let b = b.ty.as_ref().unwrap();
    assert_eq!(
        (b.origin, b.target.as_deref()),
        (Origin::Internal, Some("ex.com/m/p.S"))
    );
    assert_eq!(c.ty.as_ref().unwrap().origin, Origin::TypeParam);
    assert_eq!(d.ty.as_ref().unwrap().origin, Origin::TypeParam);
    assert_eq!(f.type_params[0].bounds[0].origin, Origin::Builtin);
    let r = sig.returns.as_ref().unwrap();
    assert_eq!((r.origin, r.target.as_deref()), (Origin::External, None));
}

#[test]
fn values() {
    let s = snap();
    let c = find(&s, &format!("{M}/pkg/actions.DefaultTolerance"));
    assert_eq!(c.kind, Kind::Constant);
    assert_eq!(c.value.as_deref(), Some("300000000000"));
    assert_eq!(
        find(&s, &format!("{M}/pkg/actions.ErrTooOld")).kind,
        Kind::Variable
    );
    let u = find(&s, &format!("{M}/pkg/actions.SigningHeader"));
    assert_eq!(u.ty.as_ref().unwrap().origin, Origin::Builtin);
}

#[test]
fn deprecated_and_tuples() {
    let json = r#"{"module":"ex.com/m","packages":[{"importPath":"ex.com/m/p","name":"p",
          "funcs":[{"name":"Old","sig":{"params":[],"results":[]},"deprecated":"use New.","doc":"Old.\n\nDeprecated: use New.\n"},
                   {"name":"Old2","sig":{"params":[],"results":[]},"doc":"X.\n\nDeprecated: gone\n"}],
          "types":[{"name":"S","kind":"struct","fields":[{"name":"A","type":"ex.com/m/p.S","tag":"`json:\"a\"`"},{"name":"B","type":"io.Reader","embedded":true}]},
                   {"name":"W","kind":"weird"}]}]}"#;
    let s = adapt(json).unwrap();
    assert_eq!(s.package, "ex.com/m");
    assert_eq!(
        find(&s, "ex.com/m/p.Old")
            .deprecated
            .as_ref()
            .unwrap()
            .message
            .as_deref(),
        Some("use New.")
    );
    assert_eq!(
        find(&s, "ex.com/m/p.Old2")
            .deprecated
            .as_ref()
            .unwrap()
            .message
            .as_deref(),
        Some("gone")
    );
    assert_eq!(find(&s, "ex.com/m/p.S").supertypes[0].ty.text, "io.Reader");
    assert_eq!(find(&s, "ex.com/m/p.S.A").ext["tag"], "`json:\"a\"`");
    assert_eq!(
        find(&s, "ex.com/m/p.S.A").ty.as_ref().unwrap().origin,
        Origin::Internal
    );
    assert_eq!(find(&s, "ex.com/m/p.W").kind, Kind::Other);
    assert_eq!(s.unresolved.len(), 1);
}
