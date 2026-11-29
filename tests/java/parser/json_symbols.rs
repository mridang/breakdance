//! Symbol ids, kinds, packages and generic members read from the JSON dump.

use crate::common::*;
use super_ast::model::*;

#[test]
fn counts_and_package() {
    let s = snap();
    assert_eq!(s.symbols.len(), 56);
    assert_eq!(s.symbols.iter().filter(|x| x.kind == Kind::Enum).count(), 2);
    assert_eq!(
        s.symbols
            .iter()
            .filter(|x| x.kind == Kind::EnumCase)
            .count(),
        7
    );
    assert_eq!(
        s.symbols
            .iter()
            .filter(|x| x.kind == Kind::Constructor)
            .count(),
        3
    );
    assert_eq!(s.package, "com.zitadel");
    assert_eq!(s.language, "java");
    assert!(s.symbols.windows(2).all(|w| w[0].id <= w[1].id));
}

#[test]
fn generic_method_fully_checked() {
    let s = snap();
    let m = get(
        &s,
        "com.zitadel.ObjectSerializer#resolveOneOf(java.lang.String,java.util.List)",
    );
    assert_eq!(m.kind, Kind::Method);
    assert_eq!(m.visibility, Visibility::Public);
    assert_eq!(m.parent.as_deref(), Some("com.zitadel.ObjectSerializer"));
    assert_eq!(m.type_params.len(), 1);
    assert_eq!(m.type_params[0].name, "T");
    assert!(m.type_params[0].bounds.is_empty());
    let sig = m.signature.as_ref().unwrap();
    assert_eq!(sig.params.len(), 2);
    let c = &sig.params[1];
    assert_eq!(c.name, "candidates");
    let ty = c.ty.as_ref().unwrap();
    assert_eq!(ty.origin, Origin::Builtin);
    assert_eq!(ty.args.len(), 1);
    let f = &ty.args[0];
    assert_eq!(f.args.len(), 2);
    assert_eq!(f.args[0].text, "java.lang.String");
    assert_eq!(f.args[1].text, "T");
    assert_eq!(f.args[1].origin, Origin::TypeParam);
    assert_eq!(f.args[1].target, None);
    assert_eq!(sig.returns.as_ref().unwrap().text, "T");
}
