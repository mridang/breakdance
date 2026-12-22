//! Builders for the PHP rule test symbols: parameters, callables and the message list of a rule.

use super::helpers::*;
use super::*;

/// A parameter of the given name, kind and native type.
pub(crate) fn param(name: &str, kind: ParamKind, ty: Option<&str>) -> ModelParam {
    ModelParam {
        name: name.into(),
        kind,
        ty: ty.map(TypeRef::text),
        optional: false,
        default: None,
    }
}

/// A callable symbol with the given owner, name, visibility and parameters.
pub(crate) fn callable(
    owner: &str,
    name: &str,
    vis: Vis,
    params: Vec<ModelParam>,
    returns: Option<&str>,
) -> Symbol {
    let mut s = member(owner, name, Kind::Method, vis);
    s.signature = Some(ModelSignature {
        params,
        returns: returns.map(TypeRef::text),
        throws: vec![],
    });
    s
}

/// The symbol with its signature marked as returning by reference.
pub(crate) fn by_ref_returning(mut s: Symbol) -> Symbol {
    s.ext
        .insert("returns_by_ref".into(), serde_json::json!(true));
    s
}

/// The findings of the named rule as `(symbol, message)` pairs.
pub(crate) fn messages(rule: &str, old: Vec<Symbol>, new: Vec<Symbol>) -> Vec<(String, String)> {
    run(rule, old, new)
        .into_iter()
        .map(|f| (f.symbol, f.message))
        .collect()
}

/// A public enum with the given id, backed by `backing` when it has one.
pub(crate) fn enumeration(id: &str, backing: Option<&str>) -> Symbol {
    let mut s = sym(id, Kind::Enum, Vis::Public);
    if let Some(backing) = backing {
        s.ext
            .insert("backingType".into(), serde_json::json!(backing));
    }
    s
}
