//! One snapshot's Dart facts, keyed by qualified name, and the lookups the rules make on them.

use super::sym::{Param, Sym};
use crate::ir::vocab::SymbolKind;
use std::collections::{BTreeMap, BTreeSet};

/// One snapshot's Dart facts, keyed by qualified name.
#[derive(Default)]
pub(super) struct Side {
    pub(super) syms: BTreeMap<String, Sym>,
    /// Public symbols whose ancestors are all public.
    pub(super) pubsym: BTreeSet<String>,
    pub(super) params: BTreeMap<String, Vec<Param>>,
    /// Written return type of callables that have one.
    pub(super) returns: BTreeMap<String, String>,
    /// Written type of non-callable symbols (fields, properties, constants) and their value.
    pub(super) attrs: BTreeMap<String, String>,
    /// Written value of symbols that carry one (constants).
    pub(super) values: BTreeMap<String, String>,
    /// Written supertypes in declaration order.
    pub(super) supers: BTreeMap<String, Vec<String>>,
    /// Raw modifier words as the snapshot spells them (`static`, `final`, `const`, `set`, ...).
    pub(super) mods: BTreeMap<String, BTreeSet<String>>,
}

impl Side {
    /// True when the symbol carries the modifier word.
    pub(super) fn has_mod(&self, q: &str, word: &str) -> bool {
        self.mods.get(q).is_some_and(|m| m.contains(word))
    }

    /// The parameters of a callable, in position order; empty when it has none.
    pub(super) fn params_of(&self, q: &str) -> &[Param] {
        self.params.get(q).map(Vec::as_slice).unwrap_or(&[])
    }

    /// A getter or read-only property, or a field that is final or const. Writers cannot use it.
    pub(super) fn is_read_only(&self, q: &str) -> bool {
        match self.syms.get(q).and_then(|s| s.kind) {
            Some(SymbolKind::Property) => !self.has_mod(q, "set"),
            _ => self.has_mod(q, "final") || self.has_mod(q, "const"),
        }
    }
}
