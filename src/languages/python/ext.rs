//! The `ext` values of a symbol: the raw fields each page object carries and the markers the
//! adapter adds. The model stores `ext` as JSON values, so this is the one place they are built.
//! Every function takes a symbol and returns it changed, so no step edits a value in place.

use super::model::{Item, Object, Parameter};
use crate::model::Symbol;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// The symbol with `key` set to `value`, replacing any value the key held.
fn set(s: Symbol, key: &str, value: Value) -> Symbol {
    let ext = s
        .ext
        .into_iter()
        .filter(|(k, _)| k != key)
        .chain(std::iter::once((key.to_string(), value)))
        .collect();
    Symbol { ext, ..s }
}

/// Keeps every raw field of `o` except its members under an `ext` key of the same name. Existing
/// keys win.
pub(super) fn stash(s: Symbol, o: &Object) -> Symbol {
    let fresh: Vec<(String, Value)> = raw_fields(o)
        .into_iter()
        .filter(|(k, _)| !s.ext.contains_key(k))
        .collect();
    let ext = s.ext.into_iter().chain(fresh).collect();
    Symbol { ext, ..s }
}

/// The object's labels under `ext.labels`, when it has any.
pub(super) fn put_labels(s: Symbol, o: &Object) -> Symbol {
    if o.labels.is_empty() {
        s
    } else {
        set(s, "labels", Value::from(o.labels.clone()))
    }
}

/// The module's `__all__` object, kept whole under `ext.__all__`.
pub(super) fn put_all(s: Symbol, all: &Object) -> Symbol {
    set(s, "__all__", raw_object(all))
}

/// Records on a symbol the fields the pages do not carry.
pub(super) fn mark_missing(s: Symbol, missing: &[&str]) -> Symbol {
    set(s, "htmlMissing", Value::from(missing.to_vec()))
}

/// Records on each symbol materialised from a base class the name of that inherited member.
pub(super) fn set_inherited_from(symbols: Vec<Symbol>, from: &str) -> Vec<Symbol> {
    symbols
        .into_iter()
        .map(|s| set(s, "inherited_from", Value::from(from)))
        .collect()
}

/// The object as one raw JSON value, members included. Used for `__all__`, which is kept whole.
fn raw_object(o: &Object) -> Value {
    let fields: Map<String, Value> = raw_fields(o).into_iter().collect();
    if o.members.is_empty() {
        return Value::Object(fields);
    }
    let members: BTreeMap<String, Value> = o
        .members
        .iter()
        .map(|(n, c)| (n.clone(), raw_object(c)))
        .collect();
    let fields = fields
        .into_iter()
        .chain(std::iter::once((
            "members".to_string(),
            Value::Object(members.into_iter().collect()),
        )))
        .collect();
    Value::Object(fields)
}

/// The raw fields of an object: its kind, name, labels, docstring and the fields its kind
/// carries. Members are left out.
fn raw_fields(o: &Object) -> Vec<(String, Value)> {
    let head = [
        Some(("kind", Value::from(o.item.kind_name()))),
        Some(("name", Value::from(o.name.as_str()))),
        (!o.labels.is_empty()).then(|| ("labels", Value::from(o.labels.clone()))),
        o.docs
            .as_deref()
            .map(|d| ("docstring", object([("value", Value::from(d))]))),
    ];
    let shape: Vec<(&str, Value)> = match &o.item {
        Item::Module => vec![],
        Item::Class { bases } => vec![("bases", Value::from(bases.clone()))],
        Item::Function {
            parameters,
            returns,
        } => vec![
            (
                "parameters",
                Value::Array(parameters.iter().map(parameter_value).collect()),
            ),
            ("returns", opt(returns.as_deref())),
        ],
        Item::Attribute { annotation, value } => vec![
            ("annotation", opt(annotation.as_deref())),
            ("value", opt(value.as_deref())),
        ],
    };
    head.into_iter()
        .flatten()
        .chain(shape)
        .map(|(k, v)| (k.to_string(), v))
        .collect()
}

/// One parameter as its JSON object.
fn parameter_value(p: &Parameter) -> Value {
    object([
        ("name", Value::from(p.name.as_str())),
        ("kind", Value::from(p.kind.as_str())),
        ("annotation", opt(p.annotation.as_deref())),
        ("default", opt(p.default.as_deref())),
    ])
}

/// A JSON object built from its key and value pairs.
fn object<const N: usize>(pairs: [(&str, Value); N]) -> Value {
    Value::Object(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

/// The text as a JSON string, or null when there is none.
fn opt(v: Option<&str>) -> Value {
    v.map_or(Value::Null, Value::from)
}
