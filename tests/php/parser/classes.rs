//! Class-like symbols: flags, supertypes, enum cases and internal tags.

use super::*;

#[test]
fn abstract_class_fully_checked() {
    let s = snap();
    let c = get(&s, "Zitadel\\Client\\AbstractApiClient");
    assert_eq!(c.kind, Kind::Class);
    assert_eq!(c.modifiers, vec!["abstract"]);
    assert_eq!(c.supertypes[0].relation, "implements");
    assert_eq!(c.supertypes[0].ty.origin, Origin::Internal);
    assert_eq!(
        c.supertypes[0].ty.target.as_deref(),
        Some("Zitadel\\Client\\ApiClient")
    );
    assert!(
        c.docs
            .as_ref()
            .unwrap()
            .starts_with("Transport-agnostic base")
    );

    let m = get(&s, "Zitadel\\Client\\AbstractApiClient::execute()");
    assert_eq!(m.visibility, Visibility::Protected);
    assert_eq!(m.modifiers, vec!["abstract"]);
    let sig = m.signature.as_ref().unwrap();
    assert_eq!(sig.params.len(), 4);
    assert_eq!(sig.params[0].name, "method");
    assert_eq!(sig.params[0].ty.as_ref().unwrap().origin, Origin::Builtin);
    assert_eq!(sig.params[3].ty.as_ref().unwrap().nullable, Some(true));
    let r = sig.returns.as_ref().unwrap();
    assert_eq!(r.text, "Zitadel\\Client\\RawHttpResponse");
    assert_eq!(sig.throws.len(), 1);
    assert_eq!(sig.throws[0].text, "ApiException");
    assert_eq!(
        m.ext["param_doc_types"]["headers"]["args"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    let k = get(
        &s,
        "Zitadel\\Client\\AbstractApiClient::SENSITIVE_HEADER_NAMES",
    );
    assert_eq!(k.kind, Kind::Constant);
    assert_eq!(k.visibility, Visibility::Protected);
    assert_eq!(
        k.value.as_deref(),
        Some("['authorization', 'cookie', 'proxy-authorization']")
    );
    assert_eq!(k.ext["doc_type"]["args"][0]["text"], "string");

    let p = get(&s, "Zitadel\\Client\\AbstractApiClient::$transportOptions");
    assert!(p.modifiers.contains(&"readonly".to_string()));
    let t = p.ty.as_ref().unwrap();
    assert_eq!(t.origin, Origin::Internal);
    assert!(t.target.is_none());
    let p = get(&s, "Zitadel\\Client\\AbstractApiClient::$closed");
    assert_eq!(p.value.as_deref(), Some("false"));
}

#[test]
fn internal_tag_and_interface_extends() {
    let s = snap();
    let internal: Vec<_> = s.symbols.iter().filter(|x| x.internal).collect();
    assert!(!internal.is_empty());
    assert!(internal.iter().all(|x| x.kind == Kind::Method));
    let i = get(&s, "Zitadel\\Client\\Auth\\HttpAwareAuthenticator");
    assert_eq!(i.supertypes[0].relation, "extends");
    assert!(
        s.symbols
            .iter()
            .filter(|x| x.parent.is_some())
            .all(|x| x.visibility != Visibility::Unknown)
    );
}

#[test]
fn enum_cases_and_synthetic_methods() {
    let s = snap();
    let e = get(&s, "Zitadel\\Client\\Models\\ActionServiceExecutionType");
    assert_eq!(e.kind, Kind::Enum);
    assert_eq!(e.ty.as_ref().unwrap().text, "string");
    let case = s
        .symbols
        .iter()
        .find(|x| x.kind == Kind::EnumCase && x.parent.as_deref() == Some(&e.id))
        .unwrap();
    assert!(case.value.as_ref().unwrap().starts_with('\''));
    assert!(s.symbols.iter().any(|x| x.ext.contains_key("synthetic")));
}
