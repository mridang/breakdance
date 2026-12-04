//! Decides which symbols are public API by checking each one and its enclosing scopes.

use crate::ir::rules::core::query::symbol_row::SymbolRow;
use std::collections::{HashMap, HashSet};

/// The set of symbol ids that are public API in one snapshot.
pub(crate) struct PublicApi {
    ids: HashSet<i64>,
}

impl PublicApi {
    /// Decides public API for every row of a snapshot.
    pub(crate) fn from_rows(rows: &[SymbolRow]) -> Self {
        let by_id: HashMap<i64, &SymbolRow> = rows.iter().map(|r| (r.id, r)).collect();
        Self {
            ids: rows
                .iter()
                .filter(|r| Self::is_public(r.id, &by_id))
                .map(|r| r.id)
                .collect(),
        }
    }

    /// Whether the symbol with this id is public API.
    pub(crate) fn contains(&self, id: i64) -> bool {
        self.ids.contains(&id)
    }

    /// A symbol is public when it is marked public and every enclosing scope is public too.
    fn is_public(id: i64, by_id: &HashMap<i64, &SymbolRow>) -> bool {
        let Some(row) = by_id.get(&id) else {
            return false;
        };
        let own = row.visibility.as_deref() == Some("public");
        let enclosing = match (&row.parent_name, row.parent_id) {
            (None, _) => true,
            (Some(name), _) if name.is_empty() => true,
            (Some(_), Some(parent)) => Self::is_public(parent, by_id),
            (Some(_), None) => false,
        };
        own && enclosing
    }
}

#[cfg(test)]
#[path = "public_api.test.rs"]
mod tests;
