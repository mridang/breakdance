//! Sample dump tests: symbol counts, determinism, and the merged YARD and RBS constructor.

use crate::common::{SAMPLE, sym};

use super_ast::model::*;
use super_ast::ruby::parser::adapt;

#[test]
fn sample_counts_and_determinism() {
    let a = adapt(SAMPLE).unwrap();
    assert_eq!(a, adapt(SAMPLE).unwrap());
    assert_eq!(a.package, "Zitadel");
    assert_eq!(a.language, "ruby");
    let n = |k: Kind| a.symbols.iter().filter(|s| s.kind == k).count();
    assert_eq!(
        (a.symbols.len(), n(Kind::Method), n(Kind::Property)),
        (80, 31, 35)
    );
    assert!(a.symbols.windows(2).all(|w| w[0].id < w[1].id));
    assert!(a.unresolved.is_empty(), "{:?}", a.unresolved);
    assert_eq!(n(Kind::Class), 7);
    assert_eq!(n(Kind::Constant), 1);
}

#[test]
fn merged_constructor_with_yard_and_rbs() {
    let a = adapt(SAMPLE).unwrap();
    let c = sym(
        &a,
        "Zitadel::Client::Auth::ZitadelAccessTokenAuthenticator#initialize",
    );
    assert_eq!(c.kind, Kind::Constructor);
    let sig = c.signature.as_ref().unwrap();
    let kinds: Vec<_> = sig
        .params
        .iter()
        .map(|p| {
            (
                p.name.as_str(),
                p.kind,
                p.ty.as_ref().unwrap().text.as_str(),
            )
        })
        .collect();
    assert_eq!(
        kinds,
        vec![
            ("host", ParamKind::KeywordOnly, "String"),
            ("token", ParamKind::KeywordOnly, "String")
        ]
    );
    assert_eq!(sig.returns.as_ref().unwrap().text, "void");
}

#[test]
fn optional_params_and_names_from_yard() {
    let a = adapt(SAMPLE).unwrap();
    let c = sym(&a, "Zitadel::Client::Api::SessionServiceApi#initialize");
    let p = &c.signature.as_ref().unwrap().params;
    assert_eq!(p.len(), 3);
    assert!(
        p.iter()
            .all(|x| x.optional && x.kind == ParamKind::Positional)
    );
    let t = p[0].ty.as_ref().unwrap();
    assert_eq!(t.text, "::Zitadel::Client::ApiClient?");
    assert_eq!(t.nullable, Some(true));
    assert_eq!(t.origin, Origin::Internal);
    assert_eq!(t.target.as_deref(), Some("Zitadel::Client::ApiClient"));
    assert_eq!(p[0].name, "api_client");
}
