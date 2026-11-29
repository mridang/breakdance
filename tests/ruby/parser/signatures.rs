//! Signature tests on the sample dump: variadic, keyword and union types, visibility, supertypes, properties and constants.

use crate::common::{SAMPLE, sym};
use super_ast::model::*;
use super_ast::ruby::parser::adapt;

#[test]
fn variadic_keyword_and_union() {
    let a = adapt(SAMPLE).unwrap();
    let m = sym(
        &a,
        "Zitadel::Client::Auth::OAuthAuthenticatorBuilder#scopes",
    );
    let p = &m.signature.as_ref().unwrap().params[0];
    assert_eq!(
        (p.name.as_str(), p.kind),
        ("auth_scopes", ParamKind::Variadic)
    );
    assert_eq!(
        m.signature.as_ref().unwrap().returns.as_ref().unwrap().text,
        "self"
    );
    assert_eq!(
        m.signature.as_ref().unwrap().throws[0].text,
        "ArgumentError"
    );
    let r = sym(&a, "Zitadel::Client::ApiClient#send_request");
    let ps = &r.signature.as_ref().unwrap().params;
    assert_eq!(ps[0].ty.as_ref().unwrap().text, "Symbol | String");
    assert_eq!(ps[0].ty.as_ref().unwrap().origin, Origin::Builtin);
    let k = ps.last().unwrap();
    assert_eq!(
        (k.name.as_str(), k.kind, k.optional),
        ("no_redirect", ParamKind::KeywordOnly, true)
    );
}

#[test]
fn visibility_static_and_supertypes() {
    let a = adapt(SAMPLE).unwrap();
    let m = sym(&a, "Zitadel::Client::Errors::ApiError.parse_error_body");
    assert_eq!(m.visibility, Visibility::Private);
    assert!(m.modifiers.contains(&"static".to_string()));
    let f = sym(&a, "Zitadel::Client::Errors::ApiError.from_response");
    assert_eq!(f.visibility, Visibility::Public);
    let c = sym(&a, "Zitadel::Client::Errors::ApiError");
    assert_eq!(c.supertypes[0].relation, "extends");
    assert!(c.supertypes[0].ty.text.contains("ZitadelError"));
    assert_eq!(c.supertypes[0].ty.origin, Origin::Internal);
    let b = sym(&a, "Zitadel::Client::Api::BetaSessionServiceApi");
    assert_eq!(b.supertypes[0].ty.text, "BaseApi");
}

#[test]
fn property_and_constant() {
    let a = adapt(SAMPLE).unwrap();
    let p = sym(&a, "Zitadel::Client::Errors::ApiError#response_headers");
    assert_eq!(p.kind, Kind::Property);
    assert!(p.modifiers.contains(&"readonly".to_string()));
    let t = p.ty.as_ref().unwrap();
    assert_eq!(t.text, "Hash[String, String]?");
    assert_eq!(t.args.len(), 2);
    assert_eq!(t.nullable, Some(true));
    let c = sym(
        &a,
        "Zitadel::Client::Auth::OAuthAuthenticatorBuilder::DEFAULT_SCOPE",
    );
    assert_eq!(c.kind, Kind::Constant);
    assert_eq!(c.ty.as_ref().unwrap().text, "String");
    assert!(c.value.as_ref().unwrap().starts_with("'openid"));
    assert!(c.docs.is_some());
    assert_eq!(
        c.parent.as_deref(),
        Some("Zitadel::Client::Auth::OAuthAuthenticatorBuilder")
    );
}
