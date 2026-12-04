//! One snapshot's symbols, indexed by qualified name and by id.

use crate::ir::schema::SymbolRow;
use crate::ir::vocab::Visibility;
use std::collections::HashMap;

/// One snapshot's symbols, indexed by qualified name and by id. A symbol is public when it and
/// every ancestor it has are public.
pub struct Side {
    symbols: Vec<SymbolRow>,
    by_name: HashMap<String, usize>,
    by_id: HashMap<i64, usize>,
}

impl Side {
    /// Indexes the symbols. The first symbol of a qualified name is the one found by name.
    pub fn new(symbols: Vec<SymbolRow>) -> Self {
        let by_name: HashMap<String, usize> = symbols
            .iter()
            .enumerate()
            .rev()
            .map(|(i, s)| (s.qualified_name.clone(), i))
            .collect();
        let by_id: HashMap<i64, usize> =
            symbols.iter().enumerate().map(|(i, s)| (s.id, i)).collect();
        Side {
            symbols,
            by_name,
            by_id,
        }
    }

    /// Every symbol of this side, in snapshot order.
    pub fn symbols(&self) -> &[SymbolRow] {
        &self.symbols
    }

    /// The public symbols of this side, in snapshot order.
    pub fn public_symbols(&self) -> impl Iterator<Item = &SymbolRow> {
        (0..self.symbols.len())
            .filter(|&i| self.public_chain(i, 0))
            .map(|i| &self.symbols[i])
    }

    /// The symbol with this id, if this side has it.
    pub fn by_id(&self, id: i64) -> Option<&SymbolRow> {
        self.by_id.get(&id).map(|&i| &self.symbols[i])
    }

    /// The first symbol with this qualified name, of any depth.
    pub fn symbol(&self, qualified: &str) -> Option<&SymbolRow> {
        self.by_name.get(qualified).map(|&i| &self.symbols[i])
    }

    /// A member: a symbol with a container, found by its qualified name.
    pub fn member(&self, qualified: &str) -> Option<&SymbolRow> {
        self.symbol(qualified).filter(|s| s.parent_id.is_some())
    }

    /// The qualified name of a symbol's container, if it has one on this side.
    pub fn container_of(&self, symbol: &SymbolRow) -> Option<&str> {
        symbol
            .parent_id
            .and_then(|p| self.by_id(p))
            .map(|parent| parent.qualified_name.as_str())
    }

    /// Whether the symbol at `index` is public and so are all of its ancestors. `depth` guards
    /// against a cycle of parents.
    fn public_chain(&self, index: usize, depth: usize) -> bool {
        let symbol = &self.symbols[index];
        if symbol.visibility != Some(Visibility::Public) || depth > self.symbols.len() {
            return false;
        }
        match symbol.parent_id {
            None => true,
            Some(parent) => self
                .by_id
                .get(&parent)
                .is_some_and(|&p| self.public_chain(p, depth + 1)),
        }
    }
}
