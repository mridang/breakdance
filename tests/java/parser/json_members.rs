//! Varargs, nested builders, enum constants, records and supertypes read from the JSON dump.

use crate::common::*;
use serde_json::json;
use super_ast::model::*;

#[test]
fn varargs_nested_builder_and_internal_targets() {
    let s = snap();
    let b = "com.zitadel.auth.OAuthAuthenticator.OAuthAuthenticatorBuilder";
    let t = get(&s, b);
    assert_eq!(t.visibility, Visibility::Protected);
    assert_eq!(t.parent, None);
    assert_eq!(t.modifiers, vec!["abstract", "static"]);
    assert_eq!(t.type_params[0].bounds[0].target.as_deref(), Some(b));
    assert_eq!(t.type_params[0].bounds[0].origin, Origin::Internal);
    let m = get(&s, &format!("{b}#scopes(java.lang.String[])"));
    let p = &m.signature.as_ref().unwrap().params[0];
    assert_eq!(p.kind, ParamKind::Variadic);
    assert!(p.optional);
    assert_eq!(m.ext["varArgs"], json!(true));
    assert_eq!(m.ext["kind"], json!("METHOD"));
    assert_eq!(m.ext["returnType"], json!("T"));
}

#[test]
fn enum_record_constant_and_supertypes() {
    let s = snap();
    let e = get(
        &s,
        "com.zitadel.model.OrganizationServiceGender#GENDER_FEMALE",
    );
    assert_eq!(e.kind, Kind::EnumCase);
    assert_eq!(e.ext["ordinal"], json!(1));
    assert!(
        get(&s, "com.zitadel.model.OrganizationServiceGender")
            .supertypes
            .is_empty()
    );
    let c = get(&s, "com.zitadel.ObjectSerializer#MAX_JSON_DEPTH");
    assert_eq!(c.kind, Kind::Constant);
    assert_eq!(c.value.as_deref(), Some("1000"));
    assert_eq!(c.ty.as_ref().unwrap().nullable, Some(false));
    let r = get(&s, "com.zitadel.ApiResult#data");
    assert_eq!(r.kind, Kind::Property);
    assert_eq!(r.ty.as_ref().unwrap().nullable, Some(true));
    let i = get(&s, "com.zitadel.ApiClient");
    assert_eq!(i.supertypes[0].relation, "extends");
    assert_eq!(i.supertypes[0].ty.origin, Origin::Builtin);
    let d = get(&s, "com.zitadel.ApiClient#close()");
    assert!(d.modifiers.contains(&"default".to_string()));
}
