//! Parser-level Swift tests: symbol-graph and DocC HTML inputs through the public adapter entry points.

use crate::common::*;
use super_ast::model::*;
use super_ast::swift::parser::adapt;

#[test]
fn properties_cases_and_inits() {
    let s = adapt(COMPOSE).unwrap();
    let p = find(&s, "TestcontainersCompose.ComposeContainer.exitCode");
    assert_eq!(p.kind, Kind::Property);
    assert_eq!(p.modifiers, vec!["let"]);
    assert_eq!(p.ty.as_ref().unwrap().text, "Int?");
    let c = find(
        &s,
        "TestcontainersCompose.ComposeError.processError(_:_:_:)",
    );
    assert_eq!(c.kind, Kind::EnumCase);
    assert_eq!(c.signature.as_ref().unwrap().params.len(), 3);
    let e = find(&s, "TestcontainersCompose.IpVersion.ipv4");
    assert!(e.signature.is_none());
    let i = find(&s, "TestcontainersCompose.PublishedPortModel.init(from:)");
    assert_eq!(i.kind, Kind::Constructor);
    assert_eq!(
        i.signature.as_ref().unwrap().params[0]
            .ty
            .as_ref()
            .unwrap()
            .text,
        "[String : Any]"
    );
    assert_eq!(
        i.signature.as_ref().unwrap().params[0]
            .ty
            .as_ref()
            .unwrap()
            .args
            .len(),
        2
    );
}

#[test]
fn conformances() {
    let s = adapt(CORE).unwrap();
    let e = find(&s, "TestcontainersCore.AuthParseError");
    let names: Vec<&str> = e.supertypes.iter().map(|t| t.ty.text.as_str()).collect();
    assert_eq!(
        names,
        vec![
            "Swift.CustomStringConvertible",
            "Swift.Error",
            "Swift.Sendable",
            "Swift.SendableMetatype"
        ]
    );
    assert!(
        e.supertypes
            .iter()
            .all(|t| t.ty.origin == Origin::Builtin && t.relation == "conforms")
    );
    let c = find(&s, "TestcontainersCore.DockerContainer");
    assert!(
        c.supertypes
            .iter()
            .any(|t| t.ty.text == "TestcontainersCore.WaitStrategyTarget"
                && t.ty.origin == Origin::Internal)
    );
}

#[test]
fn top_level_functions_and_constants() {
    let s = adapt(CORE).unwrap();
    let f = find(&s, "TestcontainersCore.parseDockerAuthConfig(_:)");
    assert_eq!(f.kind, Kind::Function);
    assert_eq!(f.parent, None);
    let sig = f.signature.as_ref().unwrap();
    assert_eq!(sig.returns.as_ref().unwrap().text, "[DockerAuthInfo]?");
    assert_eq!(sig.throws.len(), 1);
    let c = find(&s, "TestcontainersCore.testcontainersConfig");
    assert_eq!(c.kind, Kind::Constant);
    assert_eq!(c.ty.as_ref().unwrap().text, "TestcontainersConfiguration");
    assert_eq!(c.ty.as_ref().unwrap().origin, Origin::Internal);
}
