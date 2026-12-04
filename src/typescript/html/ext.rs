//! The `ext` map of a symbol: the one place this reader writes a value into it.

use crate::model::Symbol;
use serde_json::Value;

/// One value the TypeScript reader stores in a symbol's `ext` map.
pub(crate) enum Ext {
    /// A text value under the key.
    Text(&'static str, String),
    /// `true` under the key.
    Flag(&'static str),
}

impl Ext {
    /// Writes the value into the symbol's `ext` map under its key.
    pub(crate) fn apply(self, symbol: &mut Symbol) {
        match self {
            Self::Text(key, text) => {
                symbol.ext.insert(key.into(), Value::String(text));
            }
            Self::Flag(key) => {
                symbol.ext.insert(key.into(), Value::Bool(true));
            }
        }
    }
}
