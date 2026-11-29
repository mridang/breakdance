//! Abstract and class-method modifiers, and visibility from `__all__` and underscore names.

use crate::common::*;
use serde_json::Value;
use super_ast::model::*;

#[test]
fn abstract_and_classmethod_modifiers() {
    let s = snap();
    let m = get(
        &s,
        "zitadel_client.auth.authenticator.Authenticator.get_host",
    );
    assert_eq!(m.kind, Kind::Method);
    assert_eq!(m.modifiers, vec!["abstract"]);
    assert_eq!(
        m.parent.as_deref(),
        Some("zitadel_client.auth.authenticator.Authenticator")
    );
    let cm = get(&s, "zitadel_client.configuration.Configuration.builder");
    assert_eq!(cm.modifiers, vec!["classmethod"]);
    assert!(
        cm.signature
            .as_ref()
            .unwrap()
            .params
            .iter()
            .all(|p| p.name != "cls")
    );
}

#[test]
fn visibility_from_exports_and_underscores() {
    let s = snap();
    assert_eq!(
        get(&s, "zitadel_client.auth.authenticator.Authenticator").visibility,
        Visibility::Public
    );
    let priv_attr = get(
        &s,
        "zitadel_client.configuration.ConfigurationBuilder._base_url",
    );
    assert_eq!(priv_attr.visibility, Visibility::Private);
    assert!(priv_attr.internal);
    let a = get(&s, "zitadel_client.auth.Authenticator");
    assert_eq!(a.kind, Kind::Class);
    assert_eq!(a.visibility, Visibility::Public);
    assert_eq!(
        a.ext["alias_of"],
        Value::from("zitadel_client.auth.authenticator.Authenticator")
    );
    assert_eq!(
        get(&s, "zitadel_client.configuration.Mapping").visibility,
        Visibility::Private
    );
    assert!(!s.symbols.iter().any(|x| x.name == "__all__"));
}
