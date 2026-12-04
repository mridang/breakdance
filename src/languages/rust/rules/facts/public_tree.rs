//! The symbols of one snapshot indexed by id, to decide whether each one is publicly reachable.

use std::collections::HashMap;

use crate::ir::schema::SymbolRow;
use crate::ir::vocab::Visibility;

/// The rows of one snapshot by id, so a symbol's visibility can be checked against its parents.
pub struct PublicTree<'a> {
    by_id: HashMap<i64, &'a SymbolRow>,
}

impl<'a> PublicTree<'a> {
    /// Indexes the rows of one snapshot by id.
    pub fn new(rows: &'a [SymbolRow]) -> Self {
        Self {
            by_id: rows.iter().map(|row| (row.id, row)).collect(),
        }
    }

    /// Whether the symbol and every enclosing symbol is public. A parent missing from the
    /// snapshot makes its children non-public.
    pub fn is_public(&self, id: i64) -> bool {
        self.by_id.get(&id).is_some_and(|row| {
            row.visibility == Some(Visibility::Public) && self.encloses_publicly(row)
        })
    }

    /// Whether every symbol enclosing this row is public.
    fn encloses_publicly(&self, row: &SymbolRow) -> bool {
        match (&row.parent_name, row.parent_id) {
            (None, _) => true,
            (Some(name), _) if name.is_empty() => true,
            (Some(_), Some(parent)) => self.is_public(parent),
            (Some(_), None) => false,
        }
    }
}
