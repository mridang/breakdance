//! The `ext` entries of a symbol, built from typed values.
//!
//! A language keeps the facts that have no shared slot in `Symbol.ext`. [`Ext`] is the one place
//! that writes those entries: each setter names its key and its value, and [`Ext::apply`] stores
//! them on a symbol, a later value replacing an earlier one under the same key.
//!
//! Migration, per language, replaces the hand-built JSON in:
//! - `typescript/ext.rs`: the whole `Ext` enum, which becomes `text` and `flag`.
//! - `go/ext.rs`, `dart/ext.rs`, `python/ext.rs` and `rust/ext.rs`: the `entry`, `json!` and
//!   `Map` helpers that each file builds the key list with.
//! - `ruby/convert.rs`: `with_ext`, `with_annotation` and `method_ext`.
//! - `swift/convert.rs` and `java/ext.rs`: the keyed lists each assembles before `Symbol` is built.

use crate::model::Symbol;
use serde_json::Value;
use std::collections::BTreeMap;

/// A set of `ext` entries, each under its key, ready to be stored on a symbol.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Ext {
    /// The entries, by key.
    entries: BTreeMap<String, Value>,
}

impl Ext {
    /// No entries.
    pub fn new() -> Self {
        Self::default()
    }

    /// These entries with a text value under a key.
    pub fn text(self, key: &str, text: impl Into<String>) -> Self {
        self.value(key, Value::String(text.into()))
    }

    /// These entries with a text value under a key when there is one; otherwise the key is left
    /// out, so an absent fact does not appear as `null`.
    pub fn text_opt(self, key: &str, text: Option<impl Into<String>>) -> Self {
        match text {
            Some(text) => self.text(key, text),
            None => self,
        }
    }

    /// These entries with `true` under a key when `on` is set; otherwise the key is left out.
    pub fn flag(self, key: &str, on: bool) -> Self {
        if on {
            self.value(key, Value::Bool(true))
        } else {
            self
        }
    }

    /// These entries with a list of texts under a key.
    pub fn texts(self, key: &str, items: Vec<String>) -> Self {
        self.value(
            key,
            Value::Array(items.into_iter().map(Value::String).collect()),
        )
    }

    /// These entries with any JSON value under a key, for a shape the typed setters do not cover.
    pub fn value(self, key: &str, value: Value) -> Self {
        Self {
            entries: self
                .entries
                .into_iter()
                .chain(std::iter::once((key.to_string(), value)))
                .collect(),
        }
    }

    /// These entries with any JSON value under a key when there is one; otherwise the key is left
    /// out. Used by the languages whose optional facts are read as `Option`s, such as Go and Rust.
    pub fn opt_value(self, key: &str, value: Option<Value>) -> Self {
        match value {
            Some(value) => self.value(key, value),
            None => self,
        }
    }

    /// These entries with any JSON value under a key when `cond` holds; otherwise the key is left
    /// out. Used by the languages that set a fact only under a condition, such as Dart.
    pub fn when(self, cond: bool, key: &str, value: Value) -> Self {
        if cond { self.value(key, value) } else { self }
    }

    /// These entries with a value merged under a key. The first value is stored as it is. A later
    /// value that differs turns the entry into a list of distinct members in first-seen order, and
    /// a value that is itself a list contributes its items. Ruby needs this for methods declared
    /// in several places.
    pub fn merge(self, key: &str, value: Value) -> Self {
        match self.entries.get(key).cloned() {
            None => self.value(key, value),
            Some(old) if old == value => self,
            Some(old) => {
                let members = Self::members(old)
                    .into_iter()
                    .chain(Self::members(value))
                    .collect();
                self.value(key, Value::Array(Self::distinct(members)))
            }
        }
    }

    /// The items of a list, or the value itself as the only item.
    fn members(value: Value) -> Vec<Value> {
        match value {
            Value::Array(items) => items,
            other => vec![other],
        }
    }

    /// The values without repeats, in their first-seen order.
    fn distinct(values: Vec<Value>) -> Vec<Value> {
        values
            .iter()
            .enumerate()
            .filter(|&(at, v)| !values[..at].contains(v))
            .map(|(_at, v)| v.clone())
            .collect()
    }

    /// The symbol with these entries stored in its `ext` map. An entry replaces any entry the
    /// symbol already holds under the same key.
    pub fn apply(self, symbol: Symbol) -> Symbol {
        Symbol {
            ext: symbol.ext.into_iter().chain(self.entries).collect(),
            ..symbol
        }
    }
}

#[cfg(test)]
#[path = "ext.test.rs"]
mod tests;
