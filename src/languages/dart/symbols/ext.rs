//! The extension map of a symbol. This is the one place the builder writes JSON values: the facts a
//! symbol keeps that the shared model has no slot for.

mod raw;

use crate::base::html::Entry;
use crate::languages::dart::package::{Param, Sig};
use crate::model::Symbol;
use raw::raw_member;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// Writes the extension entries of one symbol.
pub(super) struct Ext<'a>(&'a mut Symbol);

impl<'a> Ext<'a> {
    /// The extension map of `sym`.
    pub(super) fn new(sym: &'a mut Symbol) -> Self {
        Self(sym)
    }

    fn put(&mut self, key: &str, value: Value) {
        self.0.ext.insert(key.to_string(), value);
    }

    /// The docstring as the page wrote it.
    pub(super) fn doc(&mut self, raw: &str) {
        self.put("doc", json!(raw));
    }

    /// The initializer as the page wrote it.
    pub(super) fn initializer(&mut self, raw: &str) {
        self.put("initializer", json!(raw));
    }

    /// The kind a declaration is dumped as.
    pub(super) fn kind(&mut self, kind: &str) {
        self.put("kind", json!(kind));
    }

    /// The id prefix of the library that declares the symbol.
    pub(super) fn declared_in(&mut self, prefix: &str) {
        self.put("declaredIn", json!(prefix));
    }

    /// Whether the symbol is exported by the entry library.
    pub(super) fn exported(&mut self, exported: bool) {
        self.put("exported", json!(exported));
    }

    /// An extension type's Dart kind.
    pub(super) fn extension_type(&mut self) {
        self.put("dartKind", json!("extension_type"));
    }

    /// A top-level getter or setter, which stands for a variable.
    pub(super) fn top_level_variable(&mut self) {
        self.put("topLevelVariable", json!(true));
    }

    /// How a constructor is made: `generative` or `factory`.
    pub(super) fn ctor_kind(&mut self, kind: &str) {
        self.put("ctorKind", json!(kind));
    }

    /// The parameters as the page lists them, by name and kind, when there are any.
    pub(super) fn parameters(&mut self, params: &[Param]) {
        if params.is_empty() {
            return;
        }
        let list = params
            .iter()
            .map(|p| json!({"name": p.name, "kind": p.kind.name()}))
            .collect();
        self.put("parameters", Value::Array(list));
    }

    /// The accessors a declared field stands for, kept aside by the section each came from.
    pub(super) fn deduped(&mut self, items: &[(&str, &Entry<Sig>)]) {
        let list = items
            .iter()
            .map(|(section, e)| json!({"section": section, "member": raw_member(e)}))
            .collect();
        self.put("dedupedMembers", Value::Array(list));
    }

    /// The entry library, its exports and the libraries its referenced types come from.
    pub(super) fn package(&mut self, entry: &str, referenced: &BTreeMap<String, Vec<String>>) {
        self.put("entry", json!(entry));
        self.put("exports", json!([]));
        let refs: Map<String, Value> = referenced
            .iter()
            .map(|(name, libs)| (name.clone(), json!(libs)))
            .collect();
        self.put("referencedTypes", Value::Object(refs));
    }
}
