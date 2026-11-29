//! One snapshot's symbols, indexed by qualified name and id, with which of them are public.

use crate::ir::schema::SymbolRow;
use crate::ir::vocab::{SymbolKind, Visibility};
use std::collections::HashMap;

/// The Griffe kind a symbol kind is compared as (`gkind`, as the removed Cozo table had it).
/// `None` for kinds Griffe's diff does not compare, and such a symbol never forms a pair.
pub fn griffe_kind(kind: Option<SymbolKind>) -> Option<&'static str> {
    use SymbolKind as K;
    Some(match kind? {
        K::Package => "module",
        K::Class
        | K::Protocol
        | K::Enum
        | K::Mixin
        | K::Struct
        | K::Interface
        | K::Trait
        | K::Union => "class",
        K::Function | K::Method | K::Constructor | K::Property => "function",
        K::Variable | K::Field | K::Constant => "attribute",
        K::TypeAlias => "type_alias",
        _ => return None,
    })
}

/// One snapshot's symbols, indexed by qualified name and by id.
pub(super) struct Side {
    pub(super) symbols: Vec<SymbolRow>,
    pub(super) by_name: HashMap<String, usize>,
    pub(super) by_id: HashMap<i64, usize>,
    /// Per symbol: public, and every ancestor public too.
    pub(super) public: Vec<bool>,
}

impl Side {
    pub(super) fn new(symbols: Vec<SymbolRow>) -> Self {
        let mut by_name = HashMap::new();
        let mut by_id = HashMap::new();
        for (i, s) in symbols.iter().enumerate() {
            by_name.entry(s.qualified_name.clone()).or_insert(i);
            by_id.insert(s.id, i);
        }
        let mut side = Side {
            symbols,
            by_name,
            by_id,
            public: Vec::new(),
        };
        side.public = (0..side.symbols.len())
            .map(|i| side.public_chain(i, 0))
            .collect();
        side
    }

    pub(super) fn public_chain(&self, index: usize, depth: usize) -> bool {
        let s = &self.symbols[index];
        if s.visibility != Some(Visibility::Public) || depth > self.symbols.len() {
            return false;
        }
        match s.parent_id {
            None => true,
            Some(parent) => self
                .by_id
                .get(&parent)
                .is_some_and(|&p| self.public_chain(p, depth + 1)),
        }
    }

    /// The first symbol with this qualified name, of any depth.
    pub(super) fn symbol(&self, qualified: &str) -> Option<&SymbolRow> {
        self.by_name.get(qualified).map(|&i| &self.symbols[i])
    }

    /// A member: a symbol with a container, found by its qualified name.
    pub(super) fn member(&self, qualified: &str) -> Option<&SymbolRow> {
        self.symbol(qualified).filter(|s| s.parent_id.is_some())
    }

    /// The qualified name of a symbol's container.
    pub(super) fn container_name(&self, s: &SymbolRow) -> Option<&str> {
        s.parent_id
            .and_then(|p| self.by_id.get(&p))
            .map(|&i| self.symbols[i].qualified_name.as_str())
    }
}
