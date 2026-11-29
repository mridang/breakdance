//! Parser-level Swift tests: symbol-graph and DocC HTML inputs through the public adapter entry points.

use crate::common::*;
use serde_json::json;
use super_ast::model::*;
use super_ast::swift::parser::adapt;

#[test]
fn function_with_labels_defaults_and_throws() {
    let s = adapt(COMPOSE).unwrap();
    let f = find(
        &s,
        "TestcontainersCompose.ComposeContainer.publisher(byPort:byHost:preferIpVersion:)",
    );
    assert_eq!(f.kind, Kind::Method);
    assert_eq!(
        f.parent.as_deref(),
        Some("TestcontainersCompose.ComposeContainer")
    );
    assert_eq!(
        f.ext["param_labels"],
        json!(["byPort", "byHost", "preferIpVersion"])
    );
    let sig = f.signature.as_ref().unwrap();
    let got: Vec<(&str, Option<&str>, Option<&str>, ParamKind)> = sig
        .params
        .iter()
        .map(|p| {
            (
                p.name.as_str(),
                p.ty.as_ref().map(|t| t.text.as_str()),
                p.default.as_deref(),
                p.kind,
            )
        })
        .collect();
    assert_eq!(
        got,
        vec![
            ("byPort", Some("Int?"), Some("nil"), ParamKind::KeywordOnly),
            (
                "byHost",
                Some("String?"),
                Some("nil"),
                ParamKind::KeywordOnly
            ),
            (
                "preferIpVersion",
                Some("IpVersion"),
                Some(".ipv4"),
                ParamKind::KeywordOnly
            ),
        ]
    );
    assert!(sig.params.iter().all(|p| p.optional));
    let ip = sig.params[2].ty.as_ref().unwrap();
    assert_eq!(ip.origin, Origin::Internal);
    assert_eq!(
        ip.target.as_deref(),
        Some("TestcontainersCompose.IpVersion")
    );
    let ret = sig.returns.as_ref().unwrap();
    assert_eq!(ret.text, "PublishedPortModel");
    assert_eq!(
        ret.target.as_deref(),
        Some("TestcontainersCompose.PublishedPortModel")
    );
    assert_eq!(sig.throws.len(), 1);
    assert_eq!(sig.params[0].ty.as_ref().unwrap().nullable, Some(true));
    assert_eq!(sig.params[0].ty.as_ref().unwrap().origin, Origin::Builtin);
}

#[test]
fn internal_name_differs_from_label() {
    let s = adapt(COMPOSE).unwrap();
    let f = find(
        &s,
        "TestcontainersCompose.DockerCompose.container(_:includeAll:)",
    );
    let sig = f.signature.as_ref().unwrap();
    assert_eq!(sig.params[0].name, "serviceName");
    assert_eq!(f.ext["param_labels"], json!(["_", "includeAll"]));
}
