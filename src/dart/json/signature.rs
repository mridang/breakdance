//! Converts the parameters and return type of a callable, keeping the flags the dump carries aside.

use super::ctx::Ctx;
use super::helpers::{Obj, b, objs, s};
use super::type_ref::type_ref;
use crate::model::*;
use serde_json::{Map, Value, json};

/// The parameters and return type of a callable, with the flags the parser keeps aside.
pub(super) fn signature(
    o: &Obj,
    ctx: &Ctx,
    unresolved: &mut Vec<Unresolved>,
    id: &str,
) -> (Signature, Value) {
    let mut flags = Map::new();
    let mut params = vec![];
    for p in objs(o, "parameters") {
        let name = s(p, "name").unwrap_or("").to_string();
        let (kind, optional) = match s(p, "kind").unwrap_or("") {
            "requiredPositional" => (ParamKind::Positional, false),
            "optionalPositional" => (ParamKind::Positional, true),
            "requiredNamed" => (ParamKind::KeywordOnly, false),
            "optionalNamed" => (ParamKind::KeywordOnly, true),
            other => {
                unresolved.push(Unresolved {
                    symbol: Some(id.to_string()),
                    reason: format!("parameter {name}: unknown kind {other:?}"),
                });
                (ParamKind::Positional, false)
            }
        };
        let f: Vec<&str> = ["covariant", "initializingFormal", "superFormal"]
            .into_iter()
            .filter(|k| b(p, k))
            .collect();
        if !f.is_empty() {
            flags.insert(name.clone(), json!(f));
        }
        params.push(Param {
            name,
            kind,
            ty: s(p, "type").map(|t| type_ref(t, p.get("nullable").and_then(Value::as_bool), ctx)),
            optional,
            default: s(p, "default").map(String::from),
        });
    }
    let sig = Signature {
        params,
        returns: s(o, "returnType").map(|t| type_ref(t, None, ctx)),
        throws: vec![],
    };
    (sig, Value::Object(flags))
}
