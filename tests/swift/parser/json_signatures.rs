//! Parser-level Swift tests: symbol-graph and DocC HTML inputs through the public adapter entry points.

use crate::common::*;
use serde_json::json;
use super_ast::model::*;
use super_ast::swift::parser::adapt;

#[test]
fn type_fully_checked() {
    let s = adapt(COMPOSE).unwrap();
    let t = find(&s, "TestcontainersCompose.ComposeContainer");
    assert_eq!(t.kind, Kind::Class);
    assert_eq!(t.name, "ComposeContainer");
    assert_eq!(t.parent, None);
    assert_eq!(t.visibility, Visibility::Public);
    assert!(t.signature.is_none());
    assert_eq!(t.supertypes.len(), 1);
    assert_eq!(t.supertypes[0].relation, "conforms");
    assert_eq!(
        t.supertypes[0].ty.text,
        "TestcontainersCore.WaitStrategyTarget"
    );
    assert_eq!(t.supertypes[0].ty.origin, Origin::External);
    assert!(t.docs.is_some());
    assert_eq!(t.ext["swift_kind"], "swift.class");
    assert!(
        t.ext["usr"]
            .as_str()
            .unwrap()
            .starts_with("s:21TestcontainersCompose")
    );
    assert!(
        t.ext["declaration"]
            .as_str()
            .unwrap()
            .contains("class ComposeContainer")
    );
    assert!(!t.ext.contains_key("container"));
}

#[test]
fn async_generic_static_closure() {
    let s = adapt(COMPOSE).unwrap();
    let f = find(&s, "TestcontainersCompose.DockerCompose.use(_:_:)");
    assert_eq!(f.modifiers, vec!["static", "async"]);
    assert_eq!(f.type_params.len(), 1);
    assert_eq!(f.type_params[0].name, "T");
    assert_eq!(f.ext["param_labels"], json!(["_", "_"]));
    let sig = f.signature.as_ref().unwrap();
    assert_eq!(sig.params[0].kind, ParamKind::PositionalOnly);
    assert_eq!(sig.params[1].kind, ParamKind::Block);
    assert_eq!(sig.params[1].name, "fn");
    assert_eq!(
        sig.params[1].ty.as_ref().unwrap().text,
        "(DockerCompose) async throws -> T"
    );
    assert_eq!(sig.returns.as_ref().unwrap().text, "T");
}
