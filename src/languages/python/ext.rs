//! The `ext` entries of a Python symbol: the raw fields each page object carries and the markers
//! the adapter adds. Every entry is written through [`Ext`]; the structured values (parameters,
//! docstring, `__all__`) are built as JSON values here and handed to `Ext::value`.

use super::model::{Item, Object, Parameter};
use crate::base::convert::Ext;
use crate::model::Symbol;
use serde_json::{Map, Value, json};

impl Object {
    /// The symbol with every raw field of this object stored under its own key. A key the symbol
    /// already holds is kept as it is.
    pub(super) fn stash(&self, symbol: Symbol) -> Symbol {
        self.raw_fields()
            .into_iter()
            .filter(|(key, _)| !symbol.ext.contains_key(key))
            .fold(Ext::new(), |ext, (key, value)| ext.value(&key, value))
            .apply(symbol)
    }

    /// The symbol with this object's labels stored under `labels`, when it has any.
    pub(super) fn put_labels(&self, symbol: Symbol) -> Symbol {
        if self.labels.is_empty() {
            symbol
        } else {
            Ext::new()
                .value("labels", Value::from(self.labels.clone()))
                .apply(symbol)
        }
    }

    /// The symbol with this object kept whole, members included, under `__all__`.
    pub(super) fn put_all(&self, symbol: Symbol) -> Symbol {
        Ext::new().value("__all__", self.raw_object()).apply(symbol)
    }

    /// The object as one raw JSON value, members included. Used for `__all__`, which is kept whole.
    fn raw_object(&self) -> Value {
        let fields: Map<String, Value> = self.raw_fields().into_iter().collect();
        if self.members.is_empty() {
            return Value::Object(fields);
        }
        let members: Map<String, Value> = self
            .members
            .iter()
            .map(|(name, child)| (name.clone(), child.raw_object()))
            .collect();
        Value::Object(
            fields
                .into_iter()
                .chain([("members".into(), Value::Object(members))])
                .collect(),
        )
    }

    /// The raw fields of this object: its kind, name, labels, docstring and the fields its kind
    /// carries. Members are left out.
    fn raw_fields(&self) -> Vec<(String, Value)> {
        let head = [
            Some(("kind", Value::from(self.item.kind_name()))),
            Some(("name", Value::from(self.name.as_str()))),
            (!self.labels.is_empty()).then(|| ("labels", Value::from(self.labels.clone()))),
            self.docs
                .as_deref()
                .map(|docs| ("docstring", json!({ "value": docs }))),
        ];
        let shape = match &self.item {
            Item::Module => vec![],
            Item::Class { bases } => vec![("bases", Value::from(bases.clone()))],
            Item::Function {
                parameters,
                returns,
            } => vec![
                (
                    "parameters",
                    Value::Array(parameters.iter().map(Parameter::value).collect()),
                ),
                ("returns", Text(returns.as_deref()).json()),
            ],
            Item::Attribute { annotation, value } => vec![
                ("annotation", Text(annotation.as_deref()).json()),
                ("value", Text(value.as_deref()).json()),
            ],
        };
        head.into_iter()
            .flatten()
            .chain(shape)
            .map(|(key, value)| (key.to_string(), value))
            .collect()
    }
}

impl Parameter {
    /// This parameter as its JSON object.
    fn value(&self) -> Value {
        json!({
            "name": self.name,
            "kind": self.kind.as_str(),
            "annotation": Text(self.annotation.as_deref()).json(),
            "default": Text(self.default.as_deref()).json(),
        })
    }
}

/// The `ext` entry that records, on each symbol materialised from a base class, the member it
/// inherits.
pub(super) struct Inherited<'a>(pub(super) &'a str);

impl Inherited<'_> {
    /// The symbols with `inherited_from` set to the inherited member's path.
    pub(super) fn mark(&self, symbols: Vec<Symbol>) -> Vec<Symbol> {
        symbols
            .into_iter()
            .map(|s| Ext::new().text("inherited_from", self.0).apply(s))
            .collect()
    }
}

/// A text that may be absent, written as a JSON string or null.
struct Text<'a>(Option<&'a str>);

impl Text<'_> {
    /// The text as a JSON string, or null when there is none.
    fn json(self) -> Value {
        self.0.map_or(Value::Null, Value::from)
    }
}
