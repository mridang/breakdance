//! Type parameters and the origin of references read from the JSON dump.

use crate::common::*;
use super_ast::model::*;

#[test]
fn type_parameter_references_are_typeparam() {
    let s = snap();
    let ret = get(
        &s,
        "com.zitadel.ObjectSerializer#resolveOneOf(java.lang.String,java.util.List)",
    )
    .signature
    .as_ref()
    .unwrap()
    .returns
    .clone()
    .unwrap();
    assert_eq!(ret.origin, Origin::TypeParam);
    assert_eq!(ret.target, None);
    let data = get(&s, "com.zitadel.ApiResult#data").ty.clone().unwrap();
    assert_eq!(data.origin, Origin::TypeParam);
    assert_eq!(data.target, None);
    let b = "com.zitadel.auth.OAuthAuthenticator.OAuthAuthenticatorBuilder";
    let scopes = get(&s, &format!("{b}#scopes(java.lang.String[])"));
    let ret = scopes.signature.as_ref().unwrap().returns.as_ref().unwrap();
    assert_eq!(ret.origin, Origin::TypeParam);
    let list = get(
        &s,
        "com.zitadel.ObjectSerializer#resolveOneOf(java.lang.String,java.util.List)",
    )
    .signature
    .as_ref()
    .unwrap()
    .params[1]
        .ty
        .as_ref()
        .unwrap();
    assert_eq!(list.origin, Origin::Builtin);
    assert_eq!(list.args[0].args[1].origin, Origin::TypeParam);
}

#[test]
fn own_package_types_missing_from_dump_are_internal() {
    let s = snap();
    let b = "com.zitadel.auth.OAuthAuthenticator.OAuthAuthenticatorBuilder";
    let open_id = get(&s, &format!("{b}#openId")).ty.as_ref().unwrap();
    assert_eq!(open_id.text, "com.zitadel.auth.OpenId");
    assert_eq!(open_id.origin, Origin::Internal);
    assert_eq!(open_id.target, None);
    let send = get(
        &s,
        "com.zitadel.ApiClient#sendRequest(java.lang.String,java.lang.String,java.util.Map,java.lang.Object)",
    );
    let ret = send.signature.as_ref().unwrap().returns.as_ref().unwrap();
    assert_eq!(ret.origin, Origin::Internal);
    assert_eq!(ret.target, None);
    let values = get(&s, "com.zitadel.model.OrganizationServiceGender#values()");
    let arr = values.signature.as_ref().unwrap().returns.as_ref().unwrap();
    assert_eq!(arr.origin, Origin::Internal);
    assert_eq!(
        arr.target.as_deref(),
        Some("com.zitadel.model.OrganizationServiceGender")
    );
}
