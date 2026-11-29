//! Checks symbol counts, ordering and parameter reading for the JSON zitadel sample.

use crate::common::*;
use super_ast::go::parser::adapt;
use super_ast::model::*;

#[test]
fn counts_and_determinism() {
    let s = snap();
    assert_eq!(s.package, M);
    assert_eq!(s.language, "go");
    assert_eq!(count(&s, Kind::Package), 12);
    assert_eq!(count(&s, Kind::Function), 79);
    assert_eq!(count(&s, Kind::Struct), 24);
    assert_eq!(count(&s, Kind::Interface), 9);
    assert_eq!(count(&s, Kind::TypeAlias), 15);
    assert_eq!(count(&s, Kind::Constant) + count(&s, Kind::Variable), 21);
    assert!(s.symbols.iter().all(|x| x.visibility == Visibility::Public));
    assert!(s.symbols.windows(2).all(|w| w[0].id < w[1].id));
    let ids: std::collections::BTreeSet<_> = s.symbols.iter().map(|x| &x.id).collect();
    assert_eq!(ids.len(), s.symbols.len());
    assert_eq!(s, adapt(SAMPLE).unwrap());
}

#[test]
fn function_with_params_and_results() {
    let s = snap();
    let f = find(&s, &format!("{M}/pkg/actions.ValidatePayloadWithTolerance"));
    assert_eq!(f.kind, Kind::Function);
    assert_eq!(f.parent.as_deref(), Some(&*format!("{M}/pkg/actions")));
    let sig = f.signature.as_ref().unwrap();
    let ps: Vec<_> = sig
        .params
        .iter()
        .map(|p| (p.name.as_str(), p.ty.as_ref().unwrap().text.as_str()))
        .collect();
    assert_eq!(
        ps,
        [
            ("payload", "[]byte"),
            ("header", "string"),
            ("signingKey", "string"),
            ("tolerance", "time.Duration")
        ]
    );
    assert_eq!(sig.params[3].ty.as_ref().unwrap().origin, Origin::Builtin);
    assert_eq!(sig.returns.as_ref().unwrap().text, "error");
    assert_eq!(sig.returns.as_ref().unwrap().origin, Origin::Builtin);
    assert!(
        f.docs
            .as_ref()
            .unwrap()
            .starts_with("ValidatePayloadWithTolerance validates")
    );
    let v = find(&s, &format!("{M}/pkg/actions.ComputeSignatureHeader"));
    let p = v.signature.as_ref().unwrap().params.last().unwrap();
    assert_eq!(p.kind, ParamKind::Variadic);
    assert_eq!(p.ty.as_ref().unwrap().text, "string");
}
