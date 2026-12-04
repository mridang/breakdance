//! The `ext` map of a symbol: the one place this reader writes a value into it.

use crate::model::Symbol;
use serde_json::Value;
use std::iter::once;

/// One value the TypeScript reader stores in a symbol's `ext` map.
pub(crate) enum Ext {
    /// A text value under the key.
    Text(&'static str, String),
    /// `true` under the key.
    Flag(&'static str),
}

impl Ext {
    /// The symbol with the value stored under its key, replacing any earlier value of that key.
    pub(crate) fn apply(self, symbol: Symbol) -> Symbol {
        let (key, value) = match self {
            Self::Text(key, text) => (key, Value::String(text)),
            Self::Flag(key) => (key, Value::Bool(true)),
        };
        Symbol {
            ext: symbol
                .ext
                .into_iter()
                .chain(once((key.to_string(), value)))
                .collect(),
            ..symbol
        }
    }
}
